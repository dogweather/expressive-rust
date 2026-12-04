# Releasing Expressive Rust

## First release

Sign in at https://crates.io/, verify your email, and create an API token authorized to publish new crates. On your local machine:

```sh
cargo login
```

Paste the token when prompted. Do not commit credentials.

## Release checklist

From a clean checkout of the release commit:

```sh
cargo test
cargo doc --no-deps
cargo package --list
cargo publish --dry-run
```

Check that the crate name is available for the initial publication, and inspect the package file list. If all checks pass:

```sh
cargo publish
```

After the registry confirms the release, tag the published commit (substitute the manifest version for later releases):

```sh
git tag v0.1.0
git push origin v0.1.0
```

For subsequent releases, update the manifest version and changelog before repeating the checklist. Published versions cannot be overwritten.

See the [Cargo publishing guide](https://doc.rust-lang.org/cargo/reference/publishing.html).
