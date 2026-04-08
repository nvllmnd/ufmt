#![no_std]

extern crate alloc;

pub const DEFAULT_FMT_CAPACITY: usize = 128;

#[macro_export]
macro_rules! format_with {
    ($mut_writer:tt, $format_string:literal, $($v:tt)*) => {{
        use core::fmt::Write;
        write!(&mut $mut_writer, $format_string, $($v)*).expect("Error occured while calling fmt::Write trait interface");
    }};
}

#[macro_export]
macro_rules! format {
    (with_capacity $hint:tt, $format_string:literal, $($v:tt)*) => {

        {

            let mut s = alloc::string::String::with_capacity($hint);
            $crate::format_with!(s, $format_string, $($v)*);
            s
        }
    };
    ($format_string:literal,$($v:tt)*) => {
        { $crate::format!(with_capacity ($crate::DEFAULT_FMT_CAPACITY), $format_string, $($v)*) }
    };


}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use super::*;

    #[test]
    fn format_works() {
        use core::fmt::Write;
        let mut ms = String::new();
        let s = format!("AYO {}", "asdf");
        assert_eq!(s, "AYO asdf");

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
}
