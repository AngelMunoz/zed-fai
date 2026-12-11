; Zed indent query (`@indent` / `@start.<token>` / `@end`).
; Offside block openers (`=`, `->`, `then`, `else`) live in config.toml.

(_ "(" ")" @end) @indent
(_ "[" "]" @end) @indent
(_ "{" "}" @end) @indent
(_ "[|" "|]" @end) @indent

(if_expression) @start.if
(match_expression) @start.match
