# Cognix development container. Rust is installed by the repository's pinned
# bootstrap script so rust-toolchain.toml remains the source of truth.
FROM mcr.microsoft.com/devcontainers/base:ubuntu-24.04

ENV DEBIAN_FRONTEND=noninteractive
ENV CARGO_HOME=/home/vscode/.cargo
ENV RUSTUP_HOME=/home/vscode/.rustup
ENV PATH=/home/vscode/.cargo/bin:${PATH}

# Base system packages used by Linux builds and common dev tooling.
# script/linux/install_build_deps remains the authoritative bootstrap.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        bash-completion \
        build-essential \
        ca-certificates \
        clang \
        cmake \
        curl \
        file \
        git \
        git-lfs \
        jq \
        libasound2-dev \
        libexpat1-dev \
        libfontconfig1-dev \
        libfreetype-dev \
        libgit2-dev \
        libssl-dev \
        pkg-config \
        python-is-python3 \
        unzip \
    && rm -rf /var/lib/apt/lists/* \
    && git lfs install --system

USER vscode
WORKDIR /workspaces/cognix
