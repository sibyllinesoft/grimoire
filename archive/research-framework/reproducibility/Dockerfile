# Grimoire-bench: Reproducibility Container for Code Retrieval Research
# Multi-stage build for optimized research environment

# Stage 1: Base environment with system dependencies
FROM ubuntu:22.04 AS base

LABEL maintainer="Grimoire Research Team"
LABEL description="Grimoire-bench: Complete reproducibility environment for code retrieval research"
LABEL version="1.0.0"

# Prevent interactive prompts during package installation
ENV DEBIAN_FRONTEND=noninteractive
ENV TZ=UTC

# Install system dependencies
RUN apt-get update && apt-get install -y \
    # Build essentials
    build-essential \
    cmake \
    git \
    curl \
    wget \
    unzip \
    # Python development
    python3.11 \
    python3.11-dev \
    python3.11-venv \
    python3-pip \
    # Node.js for TypeScript/JavaScript support
    nodejs \
    npm \
    # Rust toolchain
    rustc \
    cargo \
    # Go toolchain
    golang-1.21 \
    # Additional tools
    ripgrep \
    tree-sitter-cli \
    jq \
    htop \
    tmux \
    # LaTeX for paper generation (optional)
    texlive-latex-base \
    texlive-fonts-recommended \
    texlive-latex-extra \
    # Cleanup
    && rm -rf /var/lib/apt/lists/* \
    && apt-get clean

# Set up Go environment
ENV PATH="/usr/lib/go-1.21/bin:${PATH}"
ENV GOPATH="/opt/go"
ENV GO111MODULE=on

# Stage 2: Python environment and dependencies
FROM base AS python-env

# Create non-root user for security
RUN useradd -m -s /bin/bash researcher && \
    mkdir -p /home/researcher/grimoire-bench && \
    chown -R researcher:researcher /home/researcher

USER researcher
WORKDIR /home/researcher/grimoire-bench

# Set up Python environment
ENV PATH="/home/researcher/.local/bin:${PATH}"
ENV PYTHONPATH="/home/researcher/grimoire-bench:${PYTHONPATH}"

# Install Python dependencies with pinned versions for reproducibility
COPY requirements.txt .
RUN python3.11 -m pip install --user --no-cache-dir -r requirements.txt

# Install additional research tools
RUN python3.11 -m pip install --user \
    # Tree-sitter language bindings
    tree-sitter==0.20.1 \
    tree-sitter-python==0.20.4 \
    tree-sitter-typescript==0.20.3 \
    tree-sitter-rust==0.20.4 \
    tree-sitter-go==0.20.0 \
    tree-sitter-javascript==0.20.2 \
    # Statistical analysis
    numpy==1.24.0 \
    scipy==1.10.1 \
    pandas==1.5.3 \
    scikit-learn==1.2.2 \
    matplotlib==3.7.1 \
    seaborn==0.12.2 \
    # Natural language processing
    spacy==3.4.4 \
    nltk==3.8.1 \
    # Code analysis
    ast-decompiler==0.7.0 \
    astunparse==1.6.3 \
    # Testing and validation
    pytest==7.3.1 \
    pytest-cov==4.1.0 \
    pytest-benchmark==4.0.0

# Download spaCy language models
RUN python3.11 -m spacy download en_core_web_sm

# Stage 3: Tool installations (Comby, additional baselines)
FROM python-env AS tools

USER root

# Install Comby (structural search tool)
RUN curl -L https://github.com/comby-tools/comby/releases/download/1.8.1/comby-1.8.1-x86_64-linux.tar.gz \
    -o comby.tar.gz && \
    tar -xzf comby.tar.gz && \
    mv comby /usr/local/bin/ && \
    chmod +x /usr/local/bin/comby && \
    rm comby.tar.gz

# Install additional analysis tools
RUN curl -L https://github.com/sharkdp/fd/releases/download/v8.7.0/fd-v8.7.0-x86_64-unknown-linux-gnu.tar.gz \
    -o fd.tar.gz && \
    tar -xzf fd.tar.gz && \
    mv fd-v8.7.0-x86_64-unknown-linux-gnu/fd /usr/local/bin/ && \
    rm -rf fd.tar.gz fd-v8.7.0-x86_64-unknown-linux-gnu

USER researcher

# Stage 4: Research codebase and datasets
FROM tools AS research

# Copy research framework
COPY --chown=researcher:researcher . /home/researcher/grimoire-bench/

# Create directory structure
RUN mkdir -p \
    datasets \
    baselines \
    results \
    logs \
    debug \
    config \
    scripts \
    evaluation \
    analysis

# Set up configuration files
COPY --chown=researcher:researcher config/ config/
COPY --chown=researcher:researcher scripts/ scripts/
COPY --chown=researcher:researcher evaluation/ evaluation/
COPY --chown=researcher:researcher baselines/ baselines/

# Make scripts executable
RUN chmod +x scripts/*.sh scripts/*.py

# Set up baseline tools with proper configurations
RUN cd baselines && \
    # Tree-sitter setup
    cd tree-sitter && \
    npm install tree-sitter-cli && \
    cd .. && \
    # Verify tool installations
    which ripgrep && \
    which comby && \
    python3.11 -c "import tree_sitter; print('Tree-sitter OK')" && \
    echo "All baseline tools installed successfully"

# Stage 5: Final research environment
FROM research AS final

# Environment variables for reproducibility
ENV GRIMOIRE_BENCH_ROOT="/home/researcher/grimoire-bench"
ENV PYTHONHASHSEED=42
ENV GRIMOIRE_RANDOM_SEED=42
ENV NUMPY_RANDOM_SEED=42

# Set up data directories (will be populated by reproduction scripts)
RUN mkdir -p \
    datasets/python \
    datasets/typescript \
    datasets/rust \
    datasets/go \
    datasets/javascript \
    results/reproduction \
    results/validation \
    results/benchmarks

# Copy entry point and validation scripts
COPY --chown=researcher:researcher docker-entrypoint.sh /home/researcher/
COPY --chown=researcher:researcher scripts/validate-installation.py /home/researcher/
RUN chmod +x /home/researcher/docker-entrypoint.sh

# Health check for container validation
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD python3.11 /home/researcher/validate-installation.py || exit 1

# Default working directory
WORKDIR /home/researcher/grimoire-bench

# Expose ports for development (optional)
EXPOSE 8888 8000

# Entry point for container
ENTRYPOINT ["/home/researcher/docker-entrypoint.sh"]

# Default command: run validation and show help
CMD ["help"]

# Container metadata
LABEL org.opencontainers.image.title="Grimoire-bench"
LABEL org.opencontainers.image.description="Complete reproducibility environment for Grimoire code retrieval research"
LABEL org.opencontainers.image.version="1.0.0"
LABEL org.opencontainers.image.authors="Grimoire Research Team"
LABEL org.opencontainers.image.source="https://github.com/grimoire-research/reproducibility"
LABEL org.opencontainers.image.documentation="https://github.com/grimoire-research/reproducibility#readme"
LABEL org.opencontainers.image.licenses="MIT"

# Usage documentation in container
RUN echo "#!/bin/bash" > /home/researcher/usage.sh && \
    echo 'echo "=== Grimoire-bench Usage ==="' >> /home/researcher/usage.sh && \
    echo 'echo "Quick start:"' >> /home/researcher/usage.sh && \
    echo 'echo "  make reproduce-quick    # 5-minute validation"' >> /home/researcher/usage.sh && \
    echo 'echo "  make reproduce-full     # Complete reproduction (2h)"' >> /home/researcher/usage.sh && \
    echo 'echo "  make validate-results   # Validate against paper"' >> /home/researcher/usage.sh && \
    echo 'echo ""' >> /home/researcher/usage.sh && \
    echo 'echo "For detailed documentation: cat README.md"' >> /home/researcher/usage.sh && \
    chmod +x /home/researcher/usage.sh