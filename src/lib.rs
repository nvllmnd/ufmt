//! no_std [crate::format!] macro, providing a [std::format!] style macro to no_std environments
//!
//!
//! This crate provides a few macros and convienence improvements over the [std::format!] as well.
//!
//! ## [crate::format_with!]
//!
//! Wraps the [core::write!] macro providing an api for passing
//! custom implementations of the [core::fmt::Write] trait in a [std::format!] style
//!
//!
//! ## [crate::format_in!]
//!
//! An wrapper around the main [crate::format!] macro, providing a more
//! idiomatic style of passing a custom implementation of the [alloc::alloc::Allocator] trait.
//!
//! Do note that this macro takes the [alloc::alloc::Allocator] as the first parameter, as opposed to the
//! last parameter like [alloc::vec::Vec::with_capacity_in] and others from the [core]/[std] library. This is
//! due to the fact that the macros in this crate are variadic, and therefore cannot take an [alloc::alloc::Allocator]
//! as a last parameter.
//!
//!
//! ## [crate::format!]
//!
//! The main macro of this crate. It is intended to be used (mostly) like the [std::format!] macro:
//!
//! `// let s = ufmt::format!("{}", "format me!");`
//!
//!
//! You can also pass an initial capacity size hint like so:
//!
//! `// let s = ufmt::format!(with_capacity 4, "{}", "asdf");`
//!
//!
//! Finally, you can also pass a type that implements [alloc::alloc::Allocator] to
//! allocate the memory for the resulting formatted string.
//! (Do note that a [kos::buf::kstring::KString] is returned instead of a [alloc::string::String], when passing custom allocator)
//!
//! `// let s = ufmt::format!(alloc (mimalloc_rust::MiMalloc), "{}", "This formatted string is allocated with MiMalloc!");`
//!
#![no_std]
#![feature(allocator_api)]

extern crate alloc;

#[cfg(feature = "libc_io")]
pub mod io;

/// When using [crate::format!] without size hints or custom allocators (default, similar to [std::format!]),
/// Each string is initialized with: [String::with_capacity] and passed this value.
///
/// rational: 24 bytes is pretty small, as its the size of how much a [alloc::string::String] takes on the stack,
/// so i figure its pretty trivial to initialize each formatted string on the heap
pub const DEFAULT_FMT_CAPACITY: usize = 24;

/// a small helper for the main [crate::format!] macro, as well as an
/// api for passing custom writers to [crate::format!]
#[macro_export]
macro_rules! format_with {
    ($mut_writer:expr,  $($v:tt)*) => {{
        use core::fmt::Write;
        write!(&mut $mut_writer, $($v)*).expect("Error occured while calling fmt::Write trait interface");
    }};
}

/// no_std [crate::format!] macro.
///
/// There are 3 match branches for this macro as of now (04/08/2026).
///
/// NOTE: for some irritating reason, cargo doctest does not like the format! macro 'with_capacity' and 'alloc' syntax.
/// so the example code is commented out... (see /endrant to see my pain and suffering :D)
///
/// To pass an initial capacity hint for the resulting formatted string, use 'with_capacity' alongside
/// the first parameter:
///
///
///     `// let formatted_string = format!(with_capacity 4, "{}", "asdf");`
///
/// To pass a custom allocator to initialize the resulting formatted string with:
///
///
///     `// let formatted_string = format!(alloc mimalloc_rust::MiMalloc, "{}", "format me!");`
///
///
/// Finally, this macro works just as you would expect [std::format!] to work:
///
///
///     
///     `// let formatted_string = format!("{}", "format me!");`
///
///
///
/// /endrant:
///
/// because seeing failing tests annoys me, and ill probably come back to this project
/// in a month from now, try to run `cargo test` and see failing tests, mistake them for ACTUAL failed tests.
/// I see myself wasting hours looking for a bug that straight up isnt there trying to fix these tests. Only to realize the failed tests
/// ARE IN FUCKING DOCUMENTATION COMMENTS. I then rip my hair out, throw my computer out the window, light it on fire, and go
/// spend the rest of my life in the woods, far away from technology, where my biggest issue is figuring out a different word for real life 'rust' so that i
/// never have to think of this forsaken language again. SERIOUSLY WHO THE FUCK MAKES DOCTEST A PART OF THE FUCKING DEFAULT TEST.
/// AT LEAST DONT MAKE DOCTEST FAILS SHOW UP IN RED FUCKING TEXT COMON BRUH...
/// ugh anyway. back to it baybeee
///
#[macro_export]
macro_rules! format {
    (with_capacity $hint:expr, $($v:tt)*) => {

        {

            let mut s = alloc::string::String::with_capacity($hint);
            $crate::format_with!(s, $($v)*);
            s
        }
    };

    (alloc $allocator:expr, $($v:tt)*) => {
        {
            let mut s = kos::buf::kstring::KString::new_in($allocator);
            format_with!(s, $($v)*);
            s
        }

    };
    ($($v:tt)*) => {
        { $crate::format!(with_capacity ($crate::DEFAULT_FMT_CAPACITY), $($v)*) }
    };


}

#[macro_export]
macro_rules! format_cstr {


    (with_capacity $hint:expr, $($v:tt)*) => {

        {


            let mut s = alloc::string::String::with_capacity($hint + 1);
            $crate::format_with!(s, $($v)*);
            alloc::ffi::CString::new(s)
        }
    };

    (alloc $allocator:expr, $($v:tt)*) => {
        {
            let mut s = kos::buf::kstring::KString::new_in($allocator);
            format_with!(s, $($v)*);
            s
        }

    };
    ($($v:tt)*) => {
        { $crate::format!(with_capacity ($crate::DEFAULT_FMT_CAPACITY), $($v)*) }
    };

}

fn fmt_cstr(st: alloc::string::String) {
    let mut s = alloc::ffi::CString::new(st);
}

/// A more idiomatic syntax for formatting with a custom allocator.
/// (though the allocator parameter goes first instead of last, as this is a variadic macro, so we can't put allocator as the last parameter)
///
/// Calling this is the exact same as calling [crate::format!] with the alloc syntax: format!(alloc some_allocator, "{}", "format me!");
#[macro_export]
macro_rules! format_in {
    ($allocator:expr, $($v:tt)*) => {
       {
           $crate::format!(alloc $allocator, $($v)*)
       }
    };
}

#[cfg(test)]
mod tests {

    use alloc::vec;

    use super::*;

    #[test]
    fn format_works() {
        let s = format!("AYO {}", "asdf");
        assert_eq!(s, "AYO asdf");

        let ss = format!("anotha one! {s}");
        assert_eq!(ss, "anotha one! AYO asdf");

        let x = 50;

        let s2 = format!("format int: {}", x);
        assert_eq!(s2, "format int: 50");
    }

    #[test]
    fn with_capacity_works() {
        let s = format!(with_capacity 10, "AYO {}", "asdf");
        assert_eq!(s, "AYO asdf");

        let x = 50;

        let s2 = format!(with_capacity 14, "format int: {}", x);
        assert_eq!(s2, "format int: 50");
    }

    #[test]
    fn format_in_works() {
        use alloc::alloc::Allocator;

        let arena = kos::basic::const_static::ArenaStatic::<4096>::new();
        let x = format!(alloc arena.by_ref(), "{}", "asdf");
        assert_eq!(&x, "asdf");

        let s = format!(alloc arena.by_ref(), "{x} This is a statically allocated string btw!!!");
        assert_eq!(&s, "asdf This is a statically allocated string btw!!!");
    }
}
