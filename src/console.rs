pub fn _print(args: core::fmt::Arguments) {
    use core::fmt::Write;
    let mut w = crate::serial::SerialWriter;
    w.write_fmt(args).ok();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::console::_print(format_args!($($arg)*));
    }
}

#[macro_export]
macro_rules! println {
    ($fmt:expr $(, $arg:tt)*) => {
        $crate::print!(concat!($fmt, "\n") $(, $arg)*)
    };
}