rc-ref-cell
---

Crate exists to implement anti-patterns.

You are (generally) strongly discouraged from using
this trait, as the intended use case is something 
along the lines of

> I need to ensure I respect Rust-Lang's invariants
> while sharing data with multiple async javascript
> runtimes running on a single process.

As the three (C++, Rust, and Javascript) languages
greately differ in just about every way. 

Having a straight forward & brute force system to manage

* These pointers cannot move while they're alive
* Can I actually read this data?

