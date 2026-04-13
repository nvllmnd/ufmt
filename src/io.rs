use core::{fmt::Write, ops::Deref};

// TODO: Need to implement a nice Rust interface to wrap [libc::read],
// passing STDIN_FD as its first param so that we can
// then read from STDIN in a no_std environment

const STDIN_FD: i32 = libc::STDIN_FILENO;
const STDOUT_FD: i32 = libc::STDOUT_FILENO;
const STDERR_FD: i32 = libc::STDERR_FILENO;

/// Wrapper struct containing [libc::STDOUT_FILENO]
/// represents a handle to Stdout
#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct Stdout(i32);

/// Wrapper struct containing [libc::STDERR_FILENO]
/// represents a hanlde to Stderr
#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct Stderr(i32);

/// Constant instance of Stdout
/// see [stdout] and [stderr] for the public interface
const STDOUT: Stdout = Stdout(STDOUT_FD);

/// Constant instance of Stderr
/// see [stdout] and [stderr] for the public interface
const STDERR: Stderr = Stderr(STDERR_FD);

/// Handle to Stdout
///
/// you can use [write] on [stdout] to be able
/// to write to standard output, which is how [println] is implemented internally
pub const fn stdout() -> Stdout {
    STDOUT
}

/// Handle to Stderr
///
/// you can use [write] on [stderr] to be able
/// to write to standard output, which is how [println] is implemented internally
pub const fn stderr() -> Stderr {
    STDERR
}

impl Stdout {
    /// Inner file descriptor file number ([libc::STDOUT_FILENO])
    pub const fn handle(&self) -> i32 {
        self.0
    }
}

impl Stderr {
    /// Inner file descriptor file number ([libc::STDERR_FILENO])
    pub const fn handle(&self) -> i32 {
        self.0
    }
}

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        println_impl(self.0, s)
    }
}

impl Write for Stderr {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        println_impl(self.0, s)
    }
}

impl Deref for Stdout {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Deref for Stderr {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// A no_std implementation of [std::eprint] using [libc::write]
///
/// This should just werk as a drop-in replacement for [std]'s [eprint]
#[macro_export]
macro_rules! eprint {
    ($($v:tt)*) => {{
        use core::fmt::Write;

        write!($crate::io::stderr(), "{}", "\n")
            .expect("ufmt::io::eprint! failed to write to stderr!");
    }};
}
/// A no_std implementation of [std::eprintln] using [libc::write]
///
/// This should just werk as a drop-in replacement for [std]'s [eprintln]
#[macro_export]
macro_rules! eprintln {

    () => {{


        $crate::eprint!("{}", "\n");

    }};
    ($($v:tt)*) => {

       {
           use core::fmt::Write;

           write!($crate::io::stderr(), $($v)*).expect("ufmt::io::eprintln failed to write to stderr!");
           $crate::eprintln!();
       }
    };
}

/// A no_std implementation of [std::print] using [libc::write]
///
/// This should jsut werk as a drop-in replacement for [std]'s [print]
#[macro_export]
macro_rules! print {
    ($($v:tt)*) => {
        use core::fmt::Write;

        write!($crate::io::stdout(), $($v)*).expect("ufmt::io::print! failed to write to stdout!");
    };
}

/// A no_std implementation of [std::println] using [libc::write]
///
/// This should just werk as drop-in replacement for [std]'s [println]
#[macro_export]
macro_rules! println {
    () => {{
        $crate::print!("{}", "\n");
    }};
    ($($v:tt)*) => {{
        use core::fmt::Write;

         write!($crate::io::stdout(), $($v)*).expect("ufmt::io::println failed to write to stdout!");
         $crate::println!();
    }};
}

fn println_impl(fd: i32, s: &str) -> core::fmt::Result {
    let bytes = s.as_bytes();
    let mut bytes_written = 0;

    // NOTE: libc::write may not write the entire length
    // of given buffer upon returning, so we need to do the good 'ol
    // while loop over libc::write to make sure we write all the bytes
    // to our target file descriptor that we expected

    while bytes_written < bytes.len() {
        match write_fd(fd, &bytes[bytes_written..]) {
            Ok(n) => bytes_written += n,
            Err(_) => return core::fmt::Result::Err(core::fmt::Error),
        }
    }
    Ok(())
}

fn write_fd(fd: i32, bytes: &[u8]) -> anyhow::Result<usize> {
    let n = unsafe { libc::write(fd, bytes.as_ptr() as *const _, bytes.len()) };
    if n <= 0 {
        anyhow::bail!(
            "Failed to write {} bytes: to {}",
            bytes.len(),
            if fd == STDOUT_FD { "stdout" } else { "stderr" }
        );
    } else {
        Ok(n as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn println_works() {
        let x = 50;
        let y = 100;
        println!("X: {x}, Y: {y}");
    }

    #[test]
    fn eprintln_works() {
        let x = 50;
        let y = 100;
        eprintln!("X: {x}, Y: {y}");
    }
}
