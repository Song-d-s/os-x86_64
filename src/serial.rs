use core::fmt::Write;

// === COM1 Port Constants ===
const  COM1: u16 = 0x3F8;
const THR: u16 = COM1 + 0;      // Transmitter Holding Register (Write)
const IER: u16 = COM1 + 1;      // Interrupt Enable Register
const FCR: u16 = COM1 + 2;      // FIFO Control Register
const LCR: u16 = COM1 + 3;      // Line Control Register
const MCR: u16 = COM1 + 4;      // Modem Control Register
const LSR: u16 = COM1 + 5;      // Line Status Register

const DLL: u16 = COM1 + 0;      // Divisor Latch Low (when DLAB = 1)
const DLM: u16 = COM1 + 1;      // Divisor Latch High (when DLAB = 1)

pub fn serial_init() {
    crate::port::outb(IER, 0x00);    // 1. Disable all interrupts
    crate::port::outb(LCR, 0x80);    // 2. Enable DLAB (set MSB of LCR)
    crate::port::outb(DLL, 0x03);    // 3. Set divisor to 3 (38400 baud) - Low byte
    crate::port::outb(DLM, 0x00);    // 4. High byte of divisor
    crate::port::outb(LCR, 0x03);    // 5. Disable DLAB, set 8 bits, no parity, one stop bit
    crate::port::outb(FCR, 0xC7);    // 6. Enable FIFO, clear them, with 14-byte threshold
    crate::port::outb(MCR, 0x0B);    // 7. IRQs enabled, RTS/DSR set
}

fn serial_write_byte(b: u8) {
    // Invariant: Never write THR unless LSR bit 5 == 1
    while (crate::port::inb(LSR) & 0x20) == 0 {
        core::hint::spin_loop(); // Prevent CPU overheating while polling
    }
    crate::port::outb(THR, b);
}

pub struct SerialWriter;

impl Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.bytes() {
            if b == b'\n' {
                serial_write_byte(b'\r');
            }
            serial_write_byte(b);
        }
        Ok(())
    }
}
