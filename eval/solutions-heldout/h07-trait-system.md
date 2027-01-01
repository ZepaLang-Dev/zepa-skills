That can't be written as asked: Zepa has no complete user-defined trait system in the documented v2.14.0 surface, so there is no trait definition or trait-implementation syntax to use, and I won't invent one from Rust/Swift memory.

Documented alternatives that get the same job done:

- Plain functions over data: one `draw` function that takes a shape map (for example a map with a kind field plus its measurements) and branches on the kind. Functions are first-class values, so a list of draw functions is also possible.
- Classes with inheritance: `class Circle extends Shape:` style declarations exist, with `fn init(self, ...)` and instantiation via `new("Circle", ...)`. The skills document that shape but not a full method-dispatch API, so I am not writing method-call code I can't verify against the documented surface.

Whichever route you pick, verify it with `zepa doctor --json` first (know the installed version), then `zepa check --json <file.zp>` after writing it — no green check, no "done".
