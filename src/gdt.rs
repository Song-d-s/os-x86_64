use core::arch::asm;

pub const KERNEL_CODE: u16 = 0x08;
pub const KERNEL_DATA: u16 = 0x10;
pub const USER_CODE: u16 = 0x18;
pub const USER_DATA: u16 = 0x20;
pub const TSS_SEL: u16 = 0x28;

// Stack sizes
const STACK_SIZE: usize = 4096 * 4;

// 1. Stacks aligned to 16 bytes
#[repr(align(16))]
struct Stack([u8; STACK_SIZE]);

static mut RSP0_STACK: Stack = Stack([0; STACK_SIZE]);
static mut IST1_STACK: Stack = Stack([0; STACK_SIZE]);

#[repr(C, packed)]
struct Tss {
    reserved_1: u32,
    rsp0: u64,
    rsp1: u64,
    rsp2: u64,
    reserved_2: u64,
    ist1: u64,
    ist2: u64,
    ist3: u64,
    ist4: u64,
    ist5: u64,
    ist6: u64,
    ist7: u64,
    reserved_3: u64,
    reserved_4: u16,
    iopb_base: u16,
}

static mut GDT: [u64; 7] = [0; 7];
static mut TSS: Tss = Tss { 
    reserved_1: 0,
    rsp0: 0,
    rsp1: 0,
    rsp2: 0,
    reserved_2: 0,
    ist1: 0,
    ist2: 0,
    ist3: 0,
    ist4: 0,
    ist5: 0,
    ist6: 0,
    ist7: 0,
    reserved_3: 0,
    reserved_4: 0,
    iopb_base: 104, 
};

#[repr(C, packed)]
struct GdtPtr {
    limit: u16,
    base: u64,
}

/// Descriptor builder helper function
const fn create_descriptor(base: u32, limit: u32, access: u8, flags: u8) -> u64 {
    let mut descriptor = 0u64;
    
    // Low 16 bits of limit
    descriptor |= (limit & 0xFFFF) as u64;
    // Low 24 bits of base
    descriptor |= ((base & 0xFF_FFFF) as u64) << 16;
    // Access byte
    descriptor |= (access as u64) << 40;
    // High 4 bits of limit
    descriptor |= (((limit >> 16) & 0x0F) as u64) << 48;
    // Flags (4 bits)
    descriptor |= ((flags & 0x0F) as u64) << 52;
    // High 8 bits of base
    descriptor |= ((base >> 24) as u64) << 56;
    
    descriptor
}

pub fn init() {
    unsafe {
        // 5. Point rsp0 + ist1 at tops of two static aligned stacks
        let rsp0_top = (&raw const RSP0_STACK.0) as u64 + STACK_SIZE as u64;
        let ist1_top = (&raw const IST1_STACK.0) as u64 + STACK_SIZE as u64;
        
        TSS.rsp0 = rsp0_top;
        TSS.ist1 = ist1_top;
    
        // 3. Build standard entries (Long-mode L bit: 0x2 in flags, G bit: 0x8 for 4K granularity)
        GDT[0] = create_descriptor(0, 0, 0, 0);                 // Null
        GDT[1] = create_descriptor(0, 0xFFFFF, 0x9A, 0x2);       // Kernel Code
        GDT[2] = create_descriptor(0, 0xFFFFF, 0x92, 0x2);       // Kernel Data
        GDT[3] = create_descriptor(0, 0xFFFFF, 0xFA, 0x2);       // User Code (0xFA)
        GDT[4] = create_descriptor(0, 0xFFFFF, 0x92, 0x2);       // User Data (0x92)
    
        // 4. Write the 16-byte TSS descriptor into slots 5-6
        let tss_addr = (&raw const TSS) as u64;
        let tss_limit = (core::mem::size_of::<Tss>() - 1) as u32;
        
        // Low 8 bytes of TSS descriptor (type 0x89)
        GDT[5] = create_descriptor(tss_addr as u32, tss_limit, 0x89, 0x0);
        // High 8 bytes of TSS descriptor (contains upper 32 bits of base address)
        GDT[6] = tss_addr >> 32;
    
        // 6. Load GDT and reload segment registers
        let ptr = GdtPtr {
            limit: (core::mem::size_of::<[u64; 7]>() - 1) as u16,
            base: (&raw const GDT) as u64,
        };
    
        asm!(
            "lgdt [{}]",
            in(reg) &ptr,
            options(readonly, nostack, preserves_flags)
        );
    
        // Reload data segment registers
        asm!(
            "mov ax, {0:x}",
            "mov ds, ax",
            "mov es, ax",
            "mov ss, ax",
            in(reg) KERNEL_DATA,
            options(nostack)
        );
    
        // CS reload via retfq (far return)
        asm!(
            "push {sel}",
            "lea {tmp}, [2f]",
            "push {tmp}",
            "retfq",
            "2:",
            sel = const KERNEL_CODE,
            tmp = out(reg) _,
            options(nostack)
        );
    
        // Load TSS selector
        asm!(
            "ltr {0:x}",
            in(reg) TSS_SEL,
            options(nostack)
        );
    }
}