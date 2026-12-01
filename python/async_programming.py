import asyncio


async def fetch_data(delay):
    print(f"started fetching data with {delay}s delay")
    # simulates i/o bound work, such a s network operation
    await asyncio.sleep(delay)

    print("Finished fetched data")
    return f"Data after {delay}"


async def main():

    print("starting main")

    # schedule two tasks concurrently
    task1 = asyncio.create_task(fetch_data(2))
    task2 = asyncio.create_task(fetch_data(3))

    # Wait until both tasks complete
    result1, result2 = await asyncio.gather(task1, task2)

    print(result1)
    print(result2)
    print("Main complete")


if __name__ == "__main__":
    asyncio.run(main())
