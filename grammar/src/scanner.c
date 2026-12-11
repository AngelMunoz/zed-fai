#include "tree_sitter/parser.h"
#include <stdbool.h>
#include <stdint.h>
#include <string.h>

/*
 * Provisional external scanner for Fai.
 *
 * Handles:
 *  1. Virtual offside-layout tokens (_layout_open, _layout_sep, _layout_close),
 *     mirroring fai-syntax's restricted offside rule.
 *  2. Arbitrarily nested `(* ... *)` block comments.
 */

enum TokenType {
  LAYOUT_OPEN,
  LAYOUT_SEP,
  LAYOUT_CLOSE,
  BLOCK_COMMENT,
  STRING_CONTENT,
};

#define MAX_INDENT_DEPTH 128

typedef struct {
  uint16_t indents[MAX_INDENT_DEPTH];
  uint8_t depth;
} Scanner;

static inline bool is_ident_continue(int32_t c) {
  return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
         (c >= '0' && c <= '9') || c == '_';
}

static inline bool is_operator_char(int32_t c) {
  switch (c) {
    case '!': case '$': case '%': case '&': case '*':
    case '+': case '-': case '/': case ':': case '<':
    case '=': case '>': case '?': case '@': case '^':
    case '|': case '~':
      return true;
    default:
      return false;
  }
}

static inline void advance(TSLexer *lexer) { lexer->advance(lexer, false); }
static inline void skip(TSLexer *lexer) { lexer->advance(lexer, true); }

/*
 * Scan a nested `(* ... *)` block comment assuming `lexer->lookahead == '('`.
 * Returns true if a block comment was consumed; if the second character is not
 * `*`, returns false (leaving Tree-sitter to rewind).
 */
static bool scan_block_comment(TSLexer *lexer) {
  if (lexer->lookahead != '(') {
    return false;
  }
  advance(lexer);
  if (lexer->lookahead != '*') {
    return false;
  }
  advance(lexer);

  uint32_t nesting = 1;
  while (!lexer->eof(lexer) && nesting > 0) {
    if (lexer->lookahead == '(') {
      advance(lexer);
      if (lexer->lookahead == '*') {
        advance(lexer);
        nesting++;
      }
    } else if (lexer->lookahead == '*') {
      advance(lexer);
      if (lexer->lookahead == ')') {
        advance(lexer);
        nesting--;
      }
    } else {
      advance(lexer);
    }
  }
  lexer->mark_end(lexer);
  lexer->result_symbol = BLOCK_COMMENT;
  return true;
}

/*
 * Check whether the lookahead starts a continuation token at the reference
 * column: any operator char (covers `|`, `->`, `::`, `=`, `|>`, `+`, etc.)
 * or the keywords `else` / `then`.
 *
 * NOTE: Caller has already called `lexer->mark_end(lexer)` at the zero-width
 * boundary, so peeking forward here does not consume characters from the
 * emitted virtual layout token.
 */
static bool peek_is_continuation(TSLexer *lexer) {
  int32_t c = lexer->lookahead;
  if (is_operator_char(c)) {
    return true;
  }
  if (c == 'e') {
    advance(lexer);
    if (lexer->lookahead == 'l') {
      advance(lexer);
      if (lexer->lookahead == 's') {
        advance(lexer);
        if (lexer->lookahead == 'e') {
          advance(lexer);
          return !is_ident_continue(lexer->lookahead);
        }
      }
    }
    return false;
  }
  if (c == 't') {
    advance(lexer);
    if (lexer->lookahead == 'h') {
      advance(lexer);
      if (lexer->lookahead == 'e') {
        advance(lexer);
        if (lexer->lookahead == 'n') {
          advance(lexer);
          return !is_ident_continue(lexer->lookahead);
        }
      }
    }
    return false;
  }
  return false;
}

static bool peek_is_closing_delimiter(int32_t c) {
  return c == ')' || c == ']' || c == '}' || c == ',';
}

void *tree_sitter_fai_external_scanner_create(void) {
  Scanner *scanner = (Scanner *)calloc(1, sizeof(Scanner));
  return scanner;
}

void tree_sitter_fai_external_scanner_destroy(void *payload) {
  free(payload);
}

unsigned tree_sitter_fai_external_scanner_serialize(void *payload, char *buffer) {
  Scanner *scanner = (Scanner *)payload;
  unsigned size = 0;
  buffer[size++] = (char)scanner->depth;
  for (uint8_t i = 0; i < scanner->depth && size + 2 <= TREE_SITTER_SERIALIZATION_BUFFER_SIZE; i++) {
    buffer[size++] = (char)(scanner->indents[i] & 0xFF);
    buffer[size++] = (char)((scanner->indents[i] >> 8) & 0xFF);
  }
  return size;
}

void tree_sitter_fai_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
  Scanner *scanner = (Scanner *)payload;
  scanner->depth = 0;
  if (length == 0) {
    return;
  }
  uint8_t depth = (uint8_t)buffer[0];
  if (depth > MAX_INDENT_DEPTH) {
    depth = MAX_INDENT_DEPTH;
  }
  unsigned pos = 1;
  uint8_t count = 0;
  while (count < depth && pos + 1 < length) {
    uint16_t lo = (uint8_t)buffer[pos++];
    uint16_t hi = (uint8_t)buffer[pos++];
    scanner->indents[count++] = (uint16_t)(lo | (hi << 8));
  }
  scanner->depth = count;
}

bool tree_sitter_fai_external_scanner_scan(
  void *payload,
  TSLexer *lexer,
  const bool *valid_symbols
) {
  Scanner *scanner = (Scanner *)payload;

  /*
   * During Tree-sitter error recovery all external symbols are marked valid.
   * Only scan block comments in that state so we never corrupt the indent stack.
   */
  bool in_error_recovery = valid_symbols[LAYOUT_OPEN] &&
                           valid_symbols[LAYOUT_SEP] &&
                           valid_symbols[LAYOUT_CLOSE] &&
                           valid_symbols[BLOCK_COMMENT] &&
                           valid_symbols[STRING_CONTENT];
  if (in_error_recovery) {
    while (lexer->lookahead == ' ' || lexer->lookahead == '\t' ||
           lexer->lookahead == '\r' || lexer->lookahead == '\n') {
      skip(lexer);
    }
    return scan_block_comment(lexer);
  }

  /* Inside a string literal, never let extras (like block comments) match. */
  if (valid_symbols[STRING_CONTENT]) {
    bool has_content = false;
    while (!lexer->eof(lexer)) {
      int32_t c = lexer->lookahead;
      if (c == '"' || c == '\\' || c == '\n' || c == '\r') {
        break;
      }
      advance(lexer);
      has_content = true;
    }
    if (has_content) {
      lexer->mark_end(lexer);
      lexer->result_symbol = STRING_CONTENT;
      return true;
    }
    return false;
  }

  /* Mark zero-width end before peeking ahead for layout decisions. */
  lexer->mark_end(lexer);

  /* Check for block comment first if we are right on `(*` without needing layout. */
  bool want_layout = valid_symbols[LAYOUT_OPEN] ||
                     valid_symbols[LAYOUT_SEP] ||
                     valid_symbols[LAYOUT_CLOSE];

  if (!want_layout) {
    if (valid_symbols[BLOCK_COMMENT]) {
      while (lexer->lookahead == ' ' || lexer->lookahead == '\t' ||
             lexer->lookahead == '\r' || lexer->lookahead == '\n') {
        skip(lexer);
      }
      return scan_block_comment(lexer);
    }
    return false;
  }

  /*
   * If we are directly at `(*` on the SAME line (before any newline), prefer
   * emitting the block comment rather than peeking past it prematurely.
   */
  if (valid_symbols[BLOCK_COMMENT] && lexer->lookahead == '(') {
    advance(lexer);
    if (lexer->lookahead == '*') {
      /* Finish scanning the block comment directly. */
      advance(lexer);
      uint32_t nesting = 1;
      while (!lexer->eof(lexer) && nesting > 0) {
        if (lexer->lookahead == '(') {
          advance(lexer);
          if (lexer->lookahead == '*') {
            advance(lexer);
            nesting++;
          }
        } else if (lexer->lookahead == '*') {
          advance(lexer);
          if (lexer->lookahead == ')') {
            advance(lexer);
            nesting--;
          }
        } else {
          advance(lexer);
        }
      }
      lexer->mark_end(lexer);
      lexer->result_symbol = BLOCK_COMMENT;
      return true;
    }
    /* Wasn't `(*`; fall through — not at a newline so no layout token unless closing delimiter. */
    return false;
  }

  /* Peek across trivia to inspect the next significant token's column. */
  bool saw_newline = false;
  uint16_t col = 0;

  /*
   * We need to know what the first non-trivia char is, including `/` or `(`
   * if `skip_trivia_measuring` had to peek one char past them. To keep this
   * exact and simple, scan trivia cleanly when it's whitespace or newline,
   * and check for comments carefully.
   */
  uint16_t current_indent = scanner->depth > 0 ? scanner->indents[scanner->depth - 1] : 0;

  /* Fast path: EOF closes any open indented blocks. */
  if (lexer->eof(lexer)) {
    if (valid_symbols[LAYOUT_CLOSE] && scanner->depth > 0) {
      scanner->depth--;
      lexer->result_symbol = LAYOUT_CLOSE;
      return true;
    }
    return false;
  }

  /* Measure column of the next significant token while keeping mark_end at 0-width. */
  for (;;) {
    int32_t c = lexer->lookahead;
    if (c == ' ' || c == '\t' || c == '\r') {
      advance(lexer);
      continue;
    }
    if (c == '\n') {
      saw_newline = true;
      advance(lexer);
      continue;
    }
    if (c == '/') {
      /* Check if this is `//` comment vs `/` operator. */
      col = (uint16_t)lexer->get_column(lexer);
      advance(lexer);
      if (lexer->lookahead == '/') {
        while (!lexer->eof(lexer) && lexer->lookahead != '\n') {
          advance(lexer);
        }
        continue;
      }
      /* It's `/` (or `/=` etc.) — which is an operator (a continuation token). */
      if (saw_newline) {
        if (valid_symbols[LAYOUT_CLOSE] && scanner->depth > 0 && col < current_indent) {
          scanner->depth--;
          lexer->result_symbol = LAYOUT_CLOSE;
          return true;
        }
        if (valid_symbols[LAYOUT_OPEN] && col > current_indent && scanner->depth < MAX_INDENT_DEPTH) {
          scanner->indents[scanner->depth++] = col;
          lexer->result_symbol = LAYOUT_OPEN;
          return true;
        }
      }
      return false;
    }
    if (c == '(') {
      col = (uint16_t)lexer->get_column(lexer);
      advance(lexer);
      if (lexer->lookahead == '*') {
        advance(lexer);
        uint32_t nesting = 1;
        while (!lexer->eof(lexer) && nesting > 0) {
          if (lexer->lookahead == '\n') {
            saw_newline = true;
            advance(lexer);
          } else if (lexer->lookahead == '(') {
            advance(lexer);
            if (lexer->lookahead == '*') {
              advance(lexer);
              nesting++;
            }
          } else if (lexer->lookahead == '*') {
            advance(lexer);
            if (lexer->lookahead == ')') {
              advance(lexer);
              nesting--;
            }
          } else {
            advance(lexer);
          }
        }
        continue;
      }
      /* Next significant token is `(` at column `col` (NOT a continuation token). */
      if (saw_newline) {
        if (valid_symbols[LAYOUT_CLOSE] && scanner->depth > 0 && col < current_indent) {
          scanner->depth--;
          lexer->result_symbol = LAYOUT_CLOSE;
          return true;
        }
        if (valid_symbols[LAYOUT_OPEN] && col > current_indent && scanner->depth < MAX_INDENT_DEPTH) {
          scanner->indents[scanner->depth++] = col;
          lexer->result_symbol = LAYOUT_OPEN;
          return true;
        }
        if (valid_symbols[LAYOUT_SEP] && col <= current_indent) {
          lexer->result_symbol = LAYOUT_SEP;
          return true;
        }
      }
      return false;
    }
    break;
  }

  /* After skipping all whitespace and comments, check EOF again. */
  if (lexer->eof(lexer)) {
    if (valid_symbols[LAYOUT_CLOSE] && scanner->depth > 0) {
      scanner->depth--;
      lexer->result_symbol = LAYOUT_CLOSE;
      return true;
    }
    return false;
  }

  col = (uint16_t)lexer->get_column(lexer);

  /* Same-line closing delimiter (e.g. `(let x = 1\n  x)`) closes open inner blocks. */
  if (!saw_newline) {
    if (valid_symbols[LAYOUT_CLOSE] && scanner->depth > 0 &&
        peek_is_closing_delimiter(lexer->lookahead)) {
      scanner->depth--;
      lexer->result_symbol = LAYOUT_CLOSE;
      return true;
    }
    return false;
  }

  /* Newline transition: closing delimiter closes open blocks if dedented or at block end. */
  if (valid_symbols[LAYOUT_CLOSE] && scanner->depth > 0) {
    if (col < current_indent ||
        (col <= current_indent && peek_is_closing_delimiter(lexer->lookahead))) {
      scanner->depth--;
      lexer->result_symbol = LAYOUT_CLOSE;
      return true;
    }
  }

  /* Open an indented block when allowed and strictly further indented. */
  if (valid_symbols[LAYOUT_OPEN] && col > current_indent && scanner->depth < MAX_INDENT_DEPTH) {
    scanner->indents[scanner->depth++] = col;
    lexer->result_symbol = LAYOUT_OPEN;
    return true;
  }

  /* Separate sibling items at the reference column unless a continuation starts the line. */
  if (valid_symbols[LAYOUT_SEP] && col <= current_indent) {
    if (!peek_is_continuation(lexer) && !peek_is_closing_delimiter(lexer->lookahead)) {
      lexer->result_symbol = LAYOUT_SEP;
      return true;
    }
  }

  return false;
}
