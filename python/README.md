# Rust Port Scanning w/ Python

The scanner is written in Rust, but you can use it in Python. Weeeee!

## Installation

```bash
pip install maturin
cd python
maturin develop  # For development
maturin build    # For distribution
```

## Usage

```python
import asyncio
import eyes

async def main():
    ports = eyes.parse_ports("22,80,443,8000-8010")

    config = eyes.ScanConfig("127.0.0.1", ports)
    config.with_concurrency(100)
    config.with_timeout(1)
    config.with_verbose(True)

    await eyes.scan(config)

if __name__ == "__main__":
    asyncio.run(main())
```

## Examples

See the `examples/` directory for more usage examples.
