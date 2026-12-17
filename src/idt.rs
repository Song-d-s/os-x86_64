use core::arch::asm;

#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct Gate {
    offset_low: u16,
    selector: u16,
    ist: u8,
    type_attr: u8,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}

impl Gate {
    pub const fn init() -> Self {
       Self {
           offset_low: 0,
           selector: 0,
           ist: 0,
           type_attr: 0,
           offset_mid: 0,
           offset_high: 0,
           reserved: 0,
       } 
    }
    
    pub fn set_handler(&mut self, addr: u64, ist: u8) {
        self.offset_low = addr as u16;
        self.selector = crate::gdt::KERNEL_CODE;
        self.ist = ist & 0b111; // Only the bottom 3 bits are valid
        self.type_attr = 0x8E;   // Present, Ring 0, 32-bit/64-bit Interrupt Gate
        self.offset_mid = (addr >> 16) as u16;
        self.offset_high = (addr >> 32) as u32;
        self.reserved = 0;
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct Idtr {
    limit: u16,
    base: u64,
}

#[repr(C, packed)]
pub struct InterruptStackFrame {
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

static mut IDT: [Gate; 256] = [Gate::init(); 256];

pub fn init() {
    unsafe {
        let idt_ref = &mut *core::ptr::addr_of_mut!(IDT);

        let default_addr = generic_handler as *const () as u64;
        for vector in 0..256 {
            idt_ref[vector].set_handler(default_addr, 0);
        }
        
        idt_ref[6].set_handler(invalid_opcode_handler as *const () as u64, 0);
        idt_ref[8].set_handler(double_fault_handler as *const () as u64, 1);
        idt_ref[13].set_handler(general_protection_handler as *const () as u64, 0);
        idt_ref[14].set_handler(page_fault_handler as *const () as u64, 0);

        // Load the IDT
        let idtr = Idtr {
            limit: (core::mem::size_of::<[Gate; 256]>() - 1) as u16,
            base: core::ptr::addr_of!(IDT) as u64,
        };

        asm!("lidt [{}]", in(reg) &idtr, options(readonly, nostack, preserves_flags));
    }
}

fn hlt_loop() -> ! {
    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack));
        }
    }
}

extern "x86-interrupt" fn invalid_opcode_handler(frame: InterruptStackFrame) {
    let x = frame.rip;
    crate::println!("EXCEPTION: #UD  rip={:#x}", x);
    hlt_loop();
}

extern "x86-interrupt" fn double_fault_handler(frame: InterruptStackFrame, _error_code: u64) -> ! {
    let x = frame.rip;
    crate::println!("DOUBLE FAULT  rip={:#x}, err={:#x}", x, _error_code);
    hlt_loop();
}

extern "x86-interrupt" fn page_fault_handler(frame: InterruptStackFrame, error_code: u64) {
    let cr2: u64;
    unsafe { 
        asm!(
            "mov {}, cr2",
            out(reg) cr2,
            options(nomem, nostack)
        ); 
    }
    
    let x = frame.rip;
    crate::println!("EXCEPTION: #PF, faulting_addr={:#x}, error_code={:#x}, rip={:#x}", cr2, error_code, x);
    hlt_loop();
}

extern "x86-interrupt" fn general_protection_handler(frame: InterruptStackFrame, error_code: u64) {
    let x = frame.rip;
    crate::println!("EXCEPTION: #GP, error_code={:#x}, rip={:#x}", error_code, x);
    hlt_loop();
}

extern "x86-interrupt" fn generic_handler(frame: InterruptStackFrame) {
    let x = frame.rip;
    crate::println!("UNHANDLED INTERRUPT / EXCEPTION, rip={:#x}", x);
    hlt_loop();
}