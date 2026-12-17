# Build:  docker build -t os-x86 .
# Run:    docker run --rm -it -v "$PWD":/os os-x86
#
# No --platform: kernel is cross-compiled by Rust build-std, and
# qemu-system-x86_64 is a cross emulator, so an arm64 host runs the x86_64
# guest with a single emulation layer.
FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y \
    make \
    gcc \
    gdb \
    qemu-system-x86 \
    dosfstools \
    mtools \
    curl \
    xorriso \
    git \
    && rm -rf /var/lib/apt/lists/*

ENV RUSTUP_HOME=/opt/rustup \
    CARGO_HOME=/opt/cargo \
    PATH=/opt/cargo/bin:$PATH

RUN curl https://sh.rustup.rs -sSf | sh -s -- -y \
    --default-toolchain nightly \
    --profile minimal \
    --no-modify-path \
    && rustup component add rust-src llvm-tools --toolchain nightly

# --- Limine bootloader (prebuilt binary branch + host tool) ---
# Bump LIMINE_BRANCH if you change protocol revisions. base_revision 3 = v8+.
ARG LIMINE_BRANCH=v8.x-binary
RUN git clone https://github.com/limine-bootloader/limine.git \
        --branch=${LIMINE_BRANCH} --depth=1 /opt/limine \
    && make -C /opt/limine
ENV LIMINE_DIR=/opt/limine

WORKDIR /os
CMD ["./scripts/run.sh"]
