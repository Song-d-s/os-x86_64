#[used]
#[unsafe(link_section = ".limine_requests_start")]
static LIMINE_REQUESTS_START: [u64; 4] = [
    0xf6b8f4b39de7d1ae, 0xfab91a6940fcb9cf,
    0x785c6ed015d3e316, 0x181e920a7852b9d9,
];

#[used]
#[unsafe(link_section = ".limine_requests")]
static LIMINE_BASE_REVISION: LimineBaseRevision = LimineBaseRevision {
    magic_0: 0xf9562b2d5c95a6c8,
    magic_1: 0x6a7b384944536bdc,
    revision: 3,
};

#[used]
#[unsafe(link_section = ".limine_requests_end")]
static LIMINE_REQUESTS_END: [u64; 2] = [
    0xadc0e0531bb10d03, 0x9572709f31764c62,
];

#[repr(C)]
pub struct LimineBaseRevision {
    magic_0: u64,
    magic_1: u64,
    revision: u64,
}