# Publishing hippo-mem to crates.io and npm

For the owner. Nothing here has been published yet. The registries' rules were
checked on 29 December 2026; the links are at each point.

## Before either

- Publish only a version that is a GitHub release with all five files. The npm
  package fixes their SHA-256, and the crate should be the same code.
- **Use the project's accounts.** crates.io signs in with whatever GitHub
  account the browser is in, so check that it is the project's.
- **Name the registry** in npm commands, as below. A machine set to a company
  mirror would otherwise log in and check there. `package.json` also fixes
  `publishConfig.registry`, so the publish itself cannot go to a mirror.
- npm publishes the maintainer's email address in the package's public data.
  Sign up with one that may be public.

## What cannot be undone

- A version number is used up once published, on both.
- **crates.io**: a version is never overwritten.
  `cargo yank --version X.Y.Z hippo-mem` stops new projects from picking it but
  deletes nothing. A whole crate can be deleted only within 72 hours, or later
  if it has one owner, few downloads and nothing depends on it
  ([policies](https://crates.io/policies)). Do not count on it. A token or
  other secret in a published file stays public: revoke it.
  ([Cargo book](https://doc.rust-lang.org/cargo/reference/publishing.html))
- **npm**: a package can be unpublished within 72 hours, later only under
  [conditions](https://docs.npmjs.com/unpublishing-packages-from-the-registry).
  `name@version` is never free again. After unpublishing a whole package, no
  new version of it for 24 hours. `npm deprecate hippo-mem@X.Y.Z "why"` warns
  those who install it.

## crates.io, first time

1. Sign in at <https://crates.io> with GitHub (turn on two-factor
   authentication on that GitHub account if it is not on).
2. In *Account Settings*, add an email address and confirm it. Publishing fails
   without one.
3. Under *API Tokens*, make a token with the scopes `publish-new` and
   `publish-update`, limited to `hippo-mem`, with a short expiry
   ([scopes](https://blog.rust-lang.org/2023/06/23/improved-api-tokens-for-crates-io/)).
4. From a clean checkout of the release tag:

   ```sh
   cargo package --list          # src/, assets/ui.html, README.md, LICENSE, Cargo's own files
   cargo publish --dry-run --locked
   cargo login                   # paste the token
   cargo publish --locked
   cargo logout
   ```

   A tag from before the `include` list in `Cargo.toml` would pack `eval/` too.
   Add that line to such a checkout and commit it on a branch first.
5. Check: `cargo install --locked hippo-mem` in a scratch `CARGO_HOME`.

## npm, first time

1. Sign up at <https://www.npmjs.com> and confirm the email address.
2. Turn on two-factor authentication under *Account*, with a security key,
   Touch ID or the like
   ([how](https://docs.npmjs.com/configuring-two-factor-authentication)). Keep
   the recovery codes. Publishing needs it
   ([rule](https://docs.npmjs.com/requiring-2fa-for-package-publishing-and-settings-modification)).
3. Bring the package to the release, in a checkout that has `npm/`:

   ```sh
   gh release download vX.Y.Z -R Kaiz3n-M/hippo-mem -D /tmp/hippo-rel
   cd npm
   node scripts/release.js X.Y.Z /tmp/hippo-rel   # checksums.json and the version
   HIPPO_RELEASE_DIR=/tmp/hippo-rel npm test
   npm pack --dry-run            # ten files
   ```

   Commit what `release.js` changed.
4. Publish:

   ```sh
   R=--registry=https://registry.npmjs.org/
   npm login $R                  # opens the browser; the session lasts two hours
   npm publish --dry-run $R
   npm publish $R                # asks for the second factor
   npm logout $R
   ```

5. Check from another folder: `npx --registry=https://registry.npmjs.org/ hippo-mem@X.Y.Z --version`.

npm refuses a new name that differs only in punctuation from an existing one.
On 29 December 2026 neither `hippo-mem` nor `hippomem` existed. Both registries
forbid holding a name with an empty package
([npm](https://docs.npmjs.com/policies/disputes),
[crates.io](https://crates.io/policies)); these two do the real thing.

## Each later release

Release on GitHub first, then crates.io, then npm: the same commands as above,
without the sign-up steps. Or let GitHub Actions do both, which needs no stored
token.

## Trusted publishing (recommended, after the first publish)

GitHub Actions proves to the registry which repository and workflow it runs in,
and gets a token that lasts for that run. Both need the first version published
by hand
([crates.io](https://blog.rust-lang.org/2025/07/11/crates-io-development-update-2025-07),
[npm](https://docs.npmjs.com/trusted-publishers)).

Set up once:

- **crates.io**, crate *Settings* -> *Trusted Publishing*: owner `Kaiz3n-M`,
  repository `hippo-mem`, workflow `release.yml`, environment `release`. When a
  release has gone through that way, turn on *require trusted publishing*, which
  [refuses API tokens](https://blog.rust-lang.org/2026/01/21/crates-io-development-update).
- **npm**, package *Settings* -> *Trusted Publisher*: the same four values, and
  under *Allowed actions* tick `npm publish` (new setups allow only
  [staged publishing](https://docs.npmjs.com/staged-publishing) otherwise). The
  first publish through it must happen within 2 days of adding it, so add it
  just before a release. Afterwards choose *Require two-factor authentication
  and disallow tokens*.
- In the GitHub repository, make the environment `release`, with yourself as
  required reviewer if each publish should wait for your click.

Then add to `.github/workflows/release.yml`:

```yaml
  registries:
    needs: publish
    if: startsWith(github.ref, 'refs/tags/v')
    runs-on: ubuntu-latest
    environment: release
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: rust-lang/crates-io-auth-action@v1
        id: crates
      - run: cargo publish --locked
        env:
          CARGO_REGISTRY_TOKEN: ${{ steps.crates.outputs.token }}
      - uses: actions/setup-node@v6
        with:
          node-version: 24
          registry-url: https://registry.npmjs.org/
      - uses: actions/download-artifact@v4
        with:
          path: ${{ runner.temp }}/dist
          merge-multiple: true
      - run: node scripts/release.js "${TAG#v}" "$RUNNER_TEMP/dist" && npm test && npm publish
        working-directory: npm
```

The job computes the checksums from the files the same run has just released, so
nothing has to be committed. npm adds provenance by itself for a public
repository. This job has not been run.

## The released Linux binaries and glibc

From 0.29.0 on both Linux files need glibc 2.35 at most (Ubuntu 22.04, Debian 12
and newer): `release.yml` builds them on Ubuntu 22.04, and the job fails if a
file needs a newer one. Those of 0.18.0 to 0.28.1 were built on `ubuntu-latest`
and need more; 0.28.1 needs 2.43 on x64 and 2.38 on arm64, 0.29.0 needs 2.34 on both.

`release.js` reads the number from each binary into `checksums.json`, and the
npm package refuses an older system with a message that says to build from
source. When GitHub retires the Ubuntu 22.04 runners, build in a container with
an old glibc rather than on a newer runner.
