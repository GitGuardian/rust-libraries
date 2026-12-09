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

`MachineId::current` returns the identifier that the operating system provides
for the machine. If the operating system provides none, a random identifier is
created and stored in `~/.ggshield/machine_id`. `GG_USER_HOME_DIR` overrides the
home directory.

## User name

`User::current_name` returns the name of the user as the Python ggshield reports
it. It reads `LOGNAME`, `USER`, `LNAME` and `USERNAME` first, then asks the
operating system for the name of the user, and returns `unknown` as a last
resort.

## Example

```rust,no_run
use gg_machine_info::{Hostname, MachineId, OperatingSystem, User};

let machine_id = MachineId::current()?;
let hostname = Hostname::current();
let user_name = User::current_name();
let operating_system = OperatingSystem::current();

println!("{machine_id} {hostname:?} {user_name} {}", operating_system.id);
# Ok::<(), gg_machine_info::MachineIdError>(())
```
