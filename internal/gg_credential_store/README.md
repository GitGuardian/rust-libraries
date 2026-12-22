# gg_credential_store

This crate reads and writes the GitGuardian tokens of a device.

The crate is not on crates.io. Add it from the git repository, pinned to a tag.

```bash
cargo add gg_credential_store \
  --git https://github.com/GitGuardian/rust-libraries \
  --tag gg_credential_store-v0.1.0
```

## Storage

A user token is stored in the credential store of the operating system when it
can be used. `auth_config.yaml` then contains a marker in place of the token.
Otherwise the token is written to `auth_config.yaml` in clear text. The returned
`StoreOutcome::UserFile` contains the reason.

`auth_config.yaml` is in the ggshield config directory. `GG_CONFIG_DIR`
overrides that directory. Setting `GGSHIELD_NO_KEYRING` to any value other than
`false` or `0` keeps user tokens out of the OS store.

`delete` removes the user token of an instance from `auth_config.yaml` and from
the OS store, including a token that an earlier login left there. If the OS
store refuses the removal, a token may stay there, and the returned
`DeleteOutcome::KeptInOsStore` contains the reason.

```rust,no_run
use gg_credential_store::gg_url::DashboardUrl;
use gg_credential_store::{CredentialStore, ReadRequest, StoreOutcome, TokenInfo, TokenType};

let store = CredentialStore::new()?;
let instance: DashboardUrl = "https://dashboard.gitguardian.com".parse()?;
let info = TokenInfo {
    token_type: TokenType::PersonalAccessToken,
    expire_at: None,
    workspace_id: 42,
    name: "my token".to_owned(),
    scopes: vec!["scan".to_owned()],
};

if let StoreOutcome::UserFile { reason, path } = store.store(&instance, "token", &info, None)? {
    eprintln!("stored in clear text in {} ({reason:?})", path.display());
}
let credential = store.read(&instance, &ReadRequest::default())?;
assert_eq!(credential.token, "token");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Machine tokens

A machine token starts with `gg_mat_` and is shared by all users of the device.
Storing one requires root or administrator rights. Otherwise `store` fails with
`Cause::MachineStoreDenied`.

A machine token is stored in the machine-wide credential store of the operating
system when it can be used. Otherwise it is written to `machine_credential.yaml`
in clear text, readable by all users. The returned `StoreOutcome::MachineFile`
contains the reason.

`store` needs the machine id sent at enrollment, and fails with
`Cause::MissingMachineId` without it. `TokenInfo` holds the expiry date, scopes,
workspace and name of the token, from the enroll or renew response or from
`GET /v1/token`. If `store` fails, revoke the token.

`managed_instance` returns the instance of the machine token. It fails if
`machine_credential.yaml` cannot be used. The crate cannot remove a machine
token.

## OS stores

| System  | User tokens                            | Machine tokens            |
| ------- | -------------------------------------- | ------------------------- |
| macOS   | login keychain                         | System keychain           |
| Linux   | Secret Service of the desktop session  | `machine_credential.yaml` |
| Windows | Credential Manager of the current user | `machine_credential.yaml` |

A token is stored under the service `ggshield`, with the instance URL as the
account, as Python `keyring` stores it. On Linux and Windows, this crate and
ggshield versions that use Python `keyring` read each other's user tokens.

On macOS, only a program with a GitGuardian code signature stores tokens in a
keychain. Another program stores user tokens in `auth_config.yaml` and machine
tokens in `machine_credential.yaml`. It reads a user token from the keychain
only if the keychain or the user allows it.

## Reading

`read` returns one token for an instance. It returns the explicit token of the
request, if any. The stored tokens are then not read. Otherwise it returns the
machine token if the token belongs to the instance, can be read, grants the
required scopes of the request and has not expired. Otherwise it returns the
user token. The `Source` of the credential identifies the returned token.

A read without an explicit token fails with `Cause::NoToken` when no token is
stored. It fails with `Cause::MachineTokenSkipped` when the device has a machine
token that the read does not return, and no user token is stored. The
`SkipReason` states why.

The OS store may ask the user before it returns a user token. The read waits
for the answer. On Linux, it fails with `Cause::OsStoreLocked` after 60 seconds
without one. A request with `interactive` set to `false` forbids the question.
The machine token is read without asking the user.

```rust,no_run
use gg_credential_store::gg_url::DashboardUrl;
use gg_credential_store::{Cause, CredentialStore, ReadRequest, Source};

let store = CredentialStore::new()?;
let instance: DashboardUrl = "https://dashboard.gitguardian.com".parse()?;
let request = ReadRequest {
    required_scopes: vec!["scan".to_owned()],
    explicit_token: std::env::var("GITGUARDIAN_API_KEY").ok(),
    ..ReadRequest::default()
};

let credential = match store.read(&instance, &request) {
    Ok(credential) => credential,
    Err(err) if matches!(err.cause(), Cause::NoToken) => {
        eprintln!("no token is available for {instance}");
        return Ok(());
    }
    Err(err) => return Err(err.into()),
};
if let Source::MachineOsStore { machine_id } | Source::MachineFile { machine_id } =
    &credential.source
{
    println!("machine token of the machine {machine_id}");
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

`list` returns the stored tokens without their secrets. It returns the entries
it cannot read separately, with the reason, for example an instance with a
malformed URL or a `machine_credential.yaml` that cannot be used.

`instances` returns the instances of `auth_config.yaml` as written, including
those without an account. Each has its own token lifetime and its token, which
is the clear text of the file or the fact that the OS store holds it. The OS
store is not read.

## Errors

Every operation returns a `CredentialStoreError`. It records the instance and
the file it applies to, if any, and the `Cause`.
