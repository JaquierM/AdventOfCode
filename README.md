# Advent of Code

My solutions to the Advent of Code.

Thanks to [sanctusgee](https://github.com/sanctusgee/advent-of-code-rust-template.git) for his template.

## Usage

```bash
# Create a new day
cargo run --bin new-day <year> <day>

# Run a solution
cargo run --bin aoc run <year> <day>

# List all solutions
cargo run --bin aoc list

# Download puzzle input (requires AOC_SESSION env var)
cargo run --bin aoc download <year> <day>

# Fix registry after manual file changes
cargo run --bin registry-tool
```

To download inputs, you need two environment variables:
### 1. AOC_USER_AGENT - Your identification

To be a good internet citizen and help website admins contact you if needed, set a User-Agent that identifies you:

```bash
export AOC_USER_AGENT="github.com/<your_username>/<your-repo> (your@email.com)"
```

Example:
```bash
export AOC_USER_AGENT="github.com/alice/aoc-solutions (alice@example.com)"
```

This helps prevent rate limiting issues and follows best practices for automated requests.

For reference: see https://www.reddit.com/r/adventofcode/comments/1pa472d/reminder_please_throttle_your_aoc_traffic/

### 2. AOC_SESSION - Your session cookie

- Log in to [adventofcode.com](https://adventofcode.com)
- Open DevTools (varies by browser, usually right-click -> Inspect or Inspect Element)
- Select the `Network` tab
- Refresh the page - you should now see network requests appearing.
- Click any request whose `Domain` is `adventofcode.com`.
- In the request details, find the `Headers` section.
- Look for the `Cookies` tab on the right side.
- Copy the long hex part that starts with `session=`
- Next, export the session cookie as an environment variable with the command:

    `export AOC_SESSION="paste_the_value_here"`

Example:
    `export AOC_SESSION="3451b2c3d4e5f1234abcd554321abc123def"`

Don't commit this value.

### Generated Solution Template

Each day is scaffolded with this structure:

```rust
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2025, 1)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 1 / Year 2025");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    // Replace with your solution
    Ok(0)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // Replace with your solution
    Ok(0)
}
```

### Testing & Benchmarking

```bash
cargo test
cargo bench
```

Benchmark reports go to `target/criterion/report/index.html`.
