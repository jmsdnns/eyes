#!/usr/bin/env python3

import asyncio

import eyes


async def main():
    # calls rust function for parsing ports cli param
    ports = eyes.parse_ports("22,80,443,8000-8010,8080")
    print(f"Parsed ports: {ports}")

    # calls rust function for creating scan config
    config = eyes.ScanConfig("127.0.0.1", ports)
    config.with_concurrency(100)
    config.with_timeout(1)
    config.with_verbose(True)

    print(f"Scanning {config.target_ip} with {len(config.ports)} ports")
    print(f"Concurrency: {config.concurrency}, Timeout: {config.timeout}")

    # calls rust function to perform scan
    await eyes.scan(config)

    print("Scan complete!")


if __name__ == "__main__":
    asyncio.run(main())
