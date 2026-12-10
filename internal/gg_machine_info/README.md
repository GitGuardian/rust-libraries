# gg_machine_info

This crate identifies the machine, the user and the operating system that a
program runs on.

The crate is not on crates.io. Add it from the git repository, pinned to a tag.

```bash
cargo add gg_machine_info \
  --git https://github.com/GitGuardian/rust-libraries \
  --tag gg_machine_info-v0.1.0
```

## Machine identifier

`MachineId::current` returns the identifier of the machine. It matches the
identifier that the Python ggshield and satori report. It never fails, and it
stays the same for the life of the process.

It is the identifier that the operating system keeps for the machine. On
Windows, a value that many machines share is ignored.

If the operating system provides none, the identifier is read from
`~/.ggshield/machine_id`. If that file is missing, or another user can change
it, a random identifier is created and stored there. On Unix, a file that
another user owns is left untouched. When the identifier cannot be stored, each
run of the program gets a new one. `GG_USER_HOME_DIR` overrides the home
directory.

## User name

`User::current_name` returns the name of the user as the Python ggshield reports
it. It reads `LOGNAME`, `USER`, `LNAME` and `USERNAME` first, then asks the
operating system for the name of the user, and returns `unknown` as a last
resort.

## Example

```rust,no_run
use gg_machine_info::{Hostname, MachineId, OperatingSystem, User};

let machine_id = MachineId::current();
let hostname = Hostname::current();
let user_name = User::current_name();
let operating_system = OperatingSystem::current();

println!("{machine_id} {hostname:?} {user_name} {}", operating_system.id);
```
