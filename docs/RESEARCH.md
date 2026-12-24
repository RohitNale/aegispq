# AegisPQ — dependency & API research

Date: 2026-12-24. Toolchain: cargo 1.100.1, rustc 1.100.1.

Evidence base: crates downloaded by `cargo info` into the local registry at
`C:\Users\Shubham_Pc\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\`.
Paths below are relative to that root (`crate-version/...`), so line numbers are
reproducible from the published crate archives. Web sources are cited as URLs.
These are the **newest** crates.io versions on the research date, which is newer
than several versions assumed in the project brief (see §0).

## 0. Version matrix (crates.io latest as of 2026-12-24)

| Crate | Latest stable | Rust version / edition | Notes |
|---|---|---|---|
| `gpui` | 0.3.0 | edition 2024 | `gpui_platform` 0.3.0 supplies the entry point |
| `gpui-component` | 1.1.0 | — | pins `gpui = "=0.3.0"` exactly |
| `gpui-base` | 1.1.0 | — | unstyled state/behaviour layer under `gpui-component` |
| `russh` | 0.67.1 | `rust-version = "1.89"` | `russh::keys` embeds current `ssh-key` |
| `russh-keys` | 0.50.0-beta.7 | edition 2018, `rust-version = "1.65"` | **stale**, pins `ssh-key = "=0.6.9"`; avoid |
| `ssh-key` | 0.7.1 | `rust-version = "1.87"` | 0.7.0 added OpenSSH 10.6 hybrid PQ; 0.7.1 added standalone ML-DSA |
| `ssh-encoding` | 0.4.3 (0.4.1 for russh) | — | `pem::LineEnding` source |
| `bip39` | 3.0.0 | — | `rand = ">=0.7,<0.9"` (rand 0.8), `rand_core = ">=0.4,<0.7"` |
| `argon2` | 0.6.0 | `rust-version = "1.85"` | 0.6 renamed `simple` → `password-hash` |
| `chacha20poly1305` | 0.11.0 | `rust-version = "1.85"`, edition 2024 | built on `aead` 0.6 |
| `keyring` | 4.2.0 (`5.0.0-alpha.1` prerelease) | 4.2.0 `rust-version = "1.88"` | feature names differ from 3.x |
| `totp-rs` | 6.0.0 | `rust-version = "1.88"`, edition 2024 | **breaking rewrite**: `Builder` API |

Sources: each crate's `Cargo.toml`; `ssh-key-0.7.1/Cargo.toml`; `russh-0.67.1/Cargo.toml`;
`russh-keys-0.50.0-beta.7/Cargo.toml`; `keyring-5.0.0-alpha.1/Cargo.toml`;
`ssh-key-0.7.1/CHANGELOG.md`; `totp-rs-6.0.0/CHANGELOG.md`.

---

## 1. gpui 0.3.0 — minimal app API

There is **no `Application::new()`**. The only supported entry point is the
platform helper:

```rust
use gpui_platform::application;

fn main() {
    application().run(|cx: &mut App| {
        // open windows here with cx.open_window(...)
    });
}
```

- `gpui_platform::application() -> gpui::Application`
  (`gpui_platform-0.3.0/src/gpui_platform.rs:16`).
  `Application::with_platform(Rc<dyn Platform>)` also exists
  (`gpui-0.3.0/src/app.rs:247`).
- `Application::run<F>(self, on_finish_launching: F) where F: 'static + FnOnce(&mut App)`
  (`gpui-0.3.0/src/app.rs:317`). Builders: `.with_assets(...)`, `.with_quit_mode(QuitMode)`
  (`examples/hello_world.rs`, `examples/on_window_close_quit.rs`).
- `cx.open_window<V: 'static + Render>(&mut self, options: WindowOptions, build_root_view: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static) -> Task<anyhow::Result<WindowHandle<V>>>`
  (`gpui-0.3.0/src/app.rs:1768`). Examples chain `.detach_and_log_err(cx)`.
  `Window::new` is `pub(crate)` (`gpui-0.3.0/src/window.rs:1928`); use `cx.open_window`.
- `WindowOptions` struct fields are all `pub` and it implements `Default`
  (`gpui-0.3.0/src/platform.rs:2829`): `window_bounds`, `titlebar`,
  `focus`, `show`, `kind`, `is_movable`, `app_owns_titlebar_drag`,
  `inactive_frame_interval`, `low_power_frame_interval`, `thermal_frame_interval`,
  `is_resizable`, `is_minimizable`, `display_id`, `window_background`,
  `app_id`, `window_min_size`, `window_decorations`, `icon`, `tabbing_identifier`,
  `use_display_p3`.
- Root view: implement `Render`:

```rust
impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().gap_3().bg(rgb(0x505050)).size(px(500.0)).child(...)
    }
}
```

  (`gpui-0.3.0/examples/hello_world.rs`; prelude in `gpui-0.3.0/src/prelude.rs` exports
  `AppContext`, `Context`, `Entity`, `IntoElement`, `Render`, `RenderOnce`,
  `Styled`, `TaskExt`, `FluentBuilder`, etc.).
- `View` trait (`gpui-0.3.0/src/view.rs:208`):
  `pub trait View: 'static + Sized { fn entity_id(&self) -> Option<EntityId>; fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement; }`
  with blanket impls for `RenderOnce` and `Entity<T> where T: Render`; plus `AnyView`, `ViewElement`, `.cached(style)`.
- Stateful child owned by a parent: `window.use_state<S: 'static>(&mut self, cx: &mut App, init: impl FnOnce(&mut Self, &mut Context<S>) -> S) -> Entity<S>`
  (`gpui-0.3.0/src/window.rs:5173`, used in `examples/view_example/view_example_main.rs`).
- **No built-in text input widget.** The examples hand-roll one:
  `examples/view_example/{example_editor.rs,example_input.rs,example_text_area.rs}`
  (`#[derive(IntoElement)]`, `impl gpui::View for Input`, `.key_context("TextInput")`,
  `.track_focus(&focus_handle)`, `.cursor(CursorStyle::IBeam)`,
  `.cached(StyleRefinement::default().size_full())`). See `gpui-0.3.0/docs/contexts.md`
  and `docs/key_dispatch.md`.
- Window lifecycle / actions: `actions!(example, [CloseWindow]);`
  `cx.bind_keys([KeyBinding::new("cmd-w", CloseWindow, None)]);`
  `cx.on_window_closed(|cx, _window_id| { if cx.windows().is_empty() { cx.quit(); } }).detach();`
  (`gpui-0.3.0/src/app.rs:3132`); `window.remove_window()` in an action handler;
  `App::quit(&self)` (`src/app.rs:1456`). `QuitMode`: `Default` (= `Explicit` on macOS,
  `LastWindowClosed` elsewhere), `LastWindowClosed`, `Explicit`.
- Timers/tasks: `Context::spawn`, `Context::notify`, `Context::observe`
  (`gpui-0.3.0/src/context.rs:216,225,63`); `cx.new(|cx| ...)` builds entities.

## 2. ssh-key 0.7.1 — API and PQ support

Features (`ssh-key-0.7.1/Cargo.toml`):
`default = ["ecdsa", "rand_core", "sha2", "std"]`.
**Not default:** `ed25519`, `rsa`, `encryption`, `mldsa`, `mldsa-standalone`,
`mldsa44-ed25519`, `mldsa87-p384`, `p256`/`p384`/`p521`, `dsa`, `ppk`. Enable explicitly.

Key APIs:
- `PrivateKey::from_openssh(pem: impl AsRef<[u8]>) -> Result<Self>` (`src/private.rs:248`)
- `PrivateKey::to_openssh(&self, line_ending: LineEnding) -> Result<Zeroizing<String>>` (`:306`);
  `encode_openssh(...) -> Result<&str>` (`:292`); `write_openssh(...)` (`:439`);
  `write_openssh_file(path)` (`:455`, Unix chmod ≤ 0600); `read_openssh_file(path)` (`:427`).
- `PrivateKey::new(key_data: KeypairData, comment: impl Into<Comment>) -> Result<Self>` (`:228`)
- `PrivateKey::random<R: CryptoRng + ?Sized>(rng: &mut R, algorithm: Algorithm) -> Result<Self>` (`:646`);
  `public_key(&self) -> &PublicKey`; `encrypt` (`:519`)
- `PublicKey::from_openssh(&str) -> Result<Self>` (`src/public.rs:140`);
  `to_openssh(&self) -> Result<String>` (`:187`); `algorithm()` (`:370`);
  `key_data()` (`:383`); `fingerprint(&self, hash_alg: HashAlg) -> Fingerprint` (`:392`).
- `Fingerprint::new(algorithm: HashAlg, public_key: &public::KeyData) -> Self` (`src/fingerprint.rs:67`);
  enum `Sha256([u8;32])` / `Sha512([u8;64])`; `Display` = `SHA256:<unpadded-base64>`;
  `HashAlg { Sha256 (default), Sha512 }`. Example vector in `tests/mldsa44_ed25519.rs`:
  `SHA256:PwdCORll4fc1VZuqA0RN3k0MLS16G7vc0KffRBzIiHw`.
- `Algorithm` (`src/algorithm.rs:130`): `Dsa`, `Ecdsa { curve: EcdsaCurve }`, `Ed25519`,
  `Rsa { hash: Option<HashAlg> }`, `SkEcdsaSha2NistP256`, `SkEd25519`,
  `MlDsa44/65/87` (`mldsa-standalone`), `MlDsa44Ed25519`, `MlDsa87P384`, `Other(AlgorithmName)`.
  `EcdsaCurve { NistP256, NistP384, NistP521 }` with `as_str()` → `nistp256` etc.
  **There is no `RsaBits` enum in 0.7.1**; RSA generation takes a `usize` bit size / `DEFAULT_RSA_KEY_SIZE`.
- `LineEnding` is re-exported from `ssh_encoding::pem` (`src/pem.rs:9`;
  `ssh-encoding-0.4.3/src/lib.rs` → `pem_rfc7468` `LineEnding`).
  `KdfAlg { None, Bcrypt }`.
- `rand_core` is **0.10** (`ssh-key-0.7.1/Cargo.toml [dependencies.rand_core] version = "0.10"`).
  Any RNG passed to `PrivateKey::random` must implement `rand_core` 0.10's `CryptoRng`.
  `ed25519-dalek 3`, `curve25519-dalek 5.1`, `sha2 0.11`, `ml-dsa 0.1`, `sec1 0.8`.

PQ support:
- 0.7.0 (CHANGELOG 2026-12-04, issue #583): composite hybrid `ssh-mldsa44-ed25519`
  (ML-DSA-44 + Ed25519) and `ssh-mldsa87-p384`, interoperable with OpenSSH 10.6,
  per `draft-ietf-sshm-composite-sigs-01`.
- 0.7.1 (CHANGELOG 2026-12-19): adds **standalone** ML-DSA (`ssh-mldsa-44/65/87`,
  `mldsa-standalone` feature, from `draft-sfluhrer-ssh-mldsa-08`) plus composite
  component constructors/accessors.
- `KeypairData::MlDsa44Ed25519(..)` / `::MlDsa87P384(..)` variants
  (`src/private/keypair.rs:41-88`); `PrivateKey::random` accepts both
  (`src/private.rs:664-667`).
- `src/composite/mldsa44_ed25519/keys.rs:247`:
  `MlDsa44Ed25519Keypair { pub public, pub private }`, `::random(rng) -> Result<Self>`,
  `::from_seed`, `::algorithm()`, `::public()`;
  `MlDsa44Ed25519PrivateKey::random`, `::new(mldsa: Seed, ed25519: Ed25519PrivateKey)`,
  `::to_bytes`, `::public_key`.
- Wire layout (`src/composite.rs`, `tests/examples/mldsa44_ed25519_1.pub`):
  public key 1344 = ML-DSA pk 1312 || Ed25519 pk 32; private key 64 = ML-DSA seed 32 ||
  Ed25519 seed 32; signature 2484 = ML-DSA sig 2420 || Ed25519 sig 64.
  Signing context: `M' = "CompositeAlgorithmSignatures2025" || LABEL || u8(ctx.len()) || ctx || SHA512(msg)`,
  `LABEL = "COMPSIG-MLDSA44-Ed25519-SHA512"`.

## 3. russh 0.67.1 — use `russh::keys`, not `russh-keys`

`russh::keys` (`russh-0.67.1/src/keys/mod.rs:71-90`) re-exports
`ssh_key::{self, Algorithm, Certificate, EcdsaCurve, HashAlg, PrivateKey, PublicKey}`,
`signature`, `ssh_encoding`, and `PrivateKeyWithHashAlg`.

- `load_public_key(path) -> Result<ssh_key::PublicKey, Error>` (`src/keys/mod.rs:196`);
  `parse_public_key_base64` (`:227`);
  `load_secret_key<P: AsRef<Path>>(secret_: P, password: Option<&str>) -> Result<PrivateKey, Error>` (`:256`);
  `decode_secret_key(secret: &str, password: Option<&str>) -> Result<PrivateKey, Error>`
  (`src/keys/format/mod.rs:51`; PuTTY PPK requires `key-encryption`);
  `load_openssh_certificate` (`src/keys/mod.rs:267`);
  `encode_pkcs8_pem`, `encode_pkcs8_pem_encrypted` (`src/keys/format/mod.rs:124,133`).
- `PrivateKeyWithHashAlg::new(key: Arc<PrivateKey>, hash_alg: Option<HashAlg>) -> Self`
  (`src/keys/key.rs:97`). For RSA, `None` means legacy SHA-1 `ssh-rsa`; non-RSA ignores it.
  `Deref<Target = PrivateKey>`, `algorithm()`, `hash_alg()`.
- Loading / generating / fingerprinting (all `ssh_key` types re-exported through `russh::keys`):
  - load: `russh::keys::load_secret_key(path, passphrase)` or `PrivateKey::from_openssh(pem)`
  - generate: `PrivateKey::random(&mut rng, Algorithm::Ed25519 | Ecdsa { .. } | Rsa { hash: None } | MlDsa44Ed25519)`
  - fingerprint: `key.public_key().fingerprint(HashAlg::Sha256)`.

Features (`russh-0.67.1/Cargo.toml`, README lines 106-115):
- default: `flate2`, `aws-lc-rs`, `cipher-aes-cbc`, `cipher-aes-ctr`, `cipher-aes-gcm`,
  `kex-dh`, `kex-ecdh`, `kex-mlkem`, `kex-mlkem-nistp`, `key-ecdsa`, `key-mldsa`,
  `key-rsa`, `key-encryption`, `hash-sha1`.
- `key-mldsa = ["ssh-key/mldsa44-ed25519", "ssh-key/mldsa87-p384"]` → PQ hybrid host keys and
  pubkey auth (`ssh-mldsa44-ed25519`, `ssh-mldsa87-p384`; `src/negotiation.rs:268-271`,
  `src/keys/key.rs:156-159`).
- `kex-mlkem = [ml-kem, module-lattice, sha3, keccak]` → `mlkem768x25519-sha256`;
  `kex-mlkem-nistp` → `mlkem768nistp256-sha256`, `mlkem1024nistp384-sha384` (RFC 10042, opt-in);
  `kex-sntrup` is off by default.
- Exactly one crypto backend must be chosen: `aws-lc-rs` (default) or `ring`; README
  examples are stale (still say 0.63).
- Dependency versions: `ssh-key 0.7` with `features = ["ed25519"]`, `ssh-encoding 0.4.1`,
  `ml-kem 0.3` (opt), `aws-lc-rs 1.16.2`, `ring 0.17.14` (opt), `rand 0.10`, `rand_core 0.10`.

**Do not use the `russh-keys` crate.** `russh-keys-0.50.0-beta.7` is an abandoned
standalone crate: it pins `ssh-key = "=0.6.9"`, `ssh-encoding 0.2`, `rand 0.8`,
`getrandom 0.2`, and contains no ML-DSA/composite code (`russh-keys-0.50.0-beta.7/Cargo.toml`).
Its `russh_keys` API duplicates `russh::keys` at an older `ssh-key` version.

## 4. OpenSSH 10.6+ hybrid keys — verified format facts

Web sources (fetched 2026-12-24):
- OpenSSH release notes `https://www.openssh.com/releasenotes.html` and 10.6 notes
  `https://www.openssh.com/txt/release-10.6` (10.6 released 2026-10-06; 10.6p2 2026-11-05):
  - "All: enable hybrid post-quantum `ssh-mldsa44-ed25519` signature algorithm.
    Note that this no longer uses the `"@openssh.com"` vendor extension suffix that the
    previous experimental implementation used. Keys generated with the previous
    experimental support must be regenerated and/or removed."
  - Earlier experimental entry: "add experimental support for a composite post-quantum
    signature scheme that combines ML-DSA 44 and Ed25519 as specified in
    `draft-miller-sshm-mldsa44-ed25519-composite-sigs` ... not enabled by default ...
    `ssh-keygen -t mldsa44-ed25519`."
- `PROTOCOL.key` `https://raw.githubusercontent.com/openssh/openssh-portable/master/PROTOCOL.key`:
  OpenSSH private key container is `"openssh-key-v1"`, cipher/kdf strings, `kdfoptions`,
  N public keys, encrypted padded private list (`checkint` twice, privatekey, comment,
  pad `1,2,3,...`). bcrypt KDF options are salt + rounds. This is the container that
  `PrivateKey::from_openssh` / `to_openssh` implement.
- `draft-ietf-sshm-composite-sigs-04` (2026-12-23,
  `https://www.ietf.org/archive/id/draft-ietf-sshm-composite-sigs-04.txt`):
  defines `ssh-mldsa44-ed25519` and `ssh-mldsa87-p384` composite signatures.
  - `ssh-mldsa44-ed25519` public key = `byte[1312] mldsa_pk || byte[32] ed25519_pub` (1344 bytes).
  - Composite private key = concatenation of both seeds (`byte[32] mldsa_seed || byte[32] ed25519_seed`).
  - Signature = composite ML-DSA signature || Ed25519 signature; verification over
    domain-separated `M'`.
  - Note: RFC 9909 is about SLH-DSA in X.509, **not** SSH composites — ignore search hits
    pointing there.
- Local cross-check: `ssh-key-0.7.1/src/composite.rs` implements the same layout and
  domain-separation label; `tests/mldsa44_ed25519.rs` uses OpenSSH
  `regress/unittests/sshkey/testdata` fixtures. `ssh-key-0.7.0`'s CHANGELOG calls it
  "interoperable with OpenSSH 10.6".
- Caveat: `ssh-key 0.7.1`'s standalone `ssh-mldsa-44/65/87` comes from a separate draft
  (`draft-sfluhrer-ssh-mldsa-08`) and is not the OpenSSH 10.6 hybrid scheme.
  For OpenSSH interop, use `ssh-mldsa44-ed25519` / `ssh-mldsa87-p384`.
- Caveat for key import: keys from the pre-10.6 OpenSSH experimental algorithm used the
  `@openssh.com` suffix and must be regenerated; do not treat them as the final algorithm.

## 5. bip39 3.0.0

Features (`bip39-3.0.0/Cargo.toml`): `default = ["std"]`; `alloc`, `all-languages`,
per-language features, `rand = ["crate_rand", "rand_core"]` (rand 0.8 range),
`rand_core = ">=0.4,<0.7"`, optional `zeroize` (1.5), optional `serde`.

- `pub struct Mnemonic { lang: Language, words: [u16; 24] }` (`src/lib.rs:208-215`);
  under `zeroize` feature derives `Zeroize, ZeroizeOnDrop` (`#[cfg_attr(feature = "zeroize", ...)]`).
  Only the `Mnemonic` value is zeroized; the passphrase and derived seed are not.
- Construction:
  - `Mnemonic::from_entropy(entropy: &[u8]) -> Result<Mnemonic, Error>` (`:409`, English; 128–256 bits, multiple of 32)
  - `Mnemonic::from_entropy_in(language, entropy)` (`:362`)
  - `Mnemonic::generate(word_count: WordCount) -> Result<Mnemonic, Error>` (`:466`, `rand` feature, English)
  - `Mnemonic::generate_in(language, word_count)` (`:451`)
  - `Mnemonic::generate_in_with<R>(rng: &mut R, language, word_count)` (`:425`, `rand_core` feature, `R: RngCore + CryptoRng`)
  - `Mnemonic::parse<'a, S: Into<Cow<'a, str>>>(s: S) -> Result<Mnemonic, Error>` (`:684`, gated by `unicode-normalization`; auto-detects language)
  - `parse_in(language, s)` (`:673`), `parse_in_normalized` (`:589`), `parse_normalized` (`:666`)
- Derivation: `to_seed<'a, P: Into<Cow<'a, str>>>(&self, passphrase: P) -> [u8; 64]` (`:714`;
  PBKDF2-HMAC-SHA512, 2048 rounds, NFC normalization); `to_seed_normalized(&self, &str)` (`:703`).
- Other: `word_count()`, `words()`, `word_indices()`, `language()`, `to_entropy() -> Vec<u8>`,
  `to_entropy_array() -> ([u8; 33], usize)`, `checksum()`, `Display`, `FromStr`.
- `WordCount { Words12, Words15, Words18, Words21, Words24 }` (`:170`).
- Doc example (`src/lib.rs`): `let m = Mnemonic::generate(WordCount::Words24).unwrap();`
  and `Mnemonic::generate_in_with(&mut rng, Language::English, WordCount::Words24).unwrap()`
  using `bip39::rand::rngs::OsRng` (rand 0.8).

Pitfall: the `rand`/`rand_core` types re-exported by `bip39` are rand 0.8 era and are
incompatible with `ssh-key` 0.7.1 / `russh` 0.67.1, which use `rand_core` 0.10.
Generate the mnemonic with `bip39`'s own RNG; never pass a `rand_core 0.10` RNG to `bip39`.

## 6. Key derivation & AEAD

### argon2 0.6.0

Features (`argon2-0.6.0/Cargo.toml`): `default = ["alloc", "getrandom", "password-hash"]`;
`kdf`, `parallel`, `rand_core`, `zeroize`.
Changelog: edition 2024 / MSRV 1.85; "Rename `simple` feature to `password-hash`";
"Bump `password-hash` to v0.6"; removed `std` feature.

- `Argon2::new(algorithm: Algorithm, version: Version, params: Params) -> Self` (`src/lib.rs:241`);
  `new_with_secret(&'key [u8], Algorithm, Version, Params) -> Result<Self>` (`:256`).
- `Default for Argon2`: `Self::new(Algorithm::default(), Version::default(), Params::default())` (`:224`).
- `hash_password_into(&self, pwd: &[u8], salt: &[u8], out: &mut [u8]) -> Result<()>` (`src/lib.rs:285`);
  `hash_password_into_with_memory(&self, pwd, salt, out, memory_blocks: impl AsMut<[Block]>) -> Result<()>` (`:307`).
- `Params` (`src/params.rs`):
  - `Params::new(m_cost: u32, t_cost: u32, p_cost: u32, output_len: Option<usize>) -> Result<Self>` (`:123`)
  - constants: `DEFAULT_M_COST = 19 * 1024` KiB (≈19 MiB), `DEFAULT_T_COST = 2`, `DEFAULT_P_COST = 1`,
    `DEFAULT_OUTPUT_LEN = 32`; `MIN_M_COST = 2 * SYNC_POINTS`, `MIN_T_COST = 1`, `MIN_P_COST = 1`, `MAX_P_COST = 0xFFFFFF`.
  - `Params::DEFAULT` (`:91`), `impl Default for Params` (`:264`).
  - `ParamsBuilder::DEFAULT` (`:591`), `Default for ParamsBuilder` (`:604`);
    `ParamsBuilder::new()` (`:516`), setters `.m_cost()`, `.t_cost()`, `.p_cost()`, `.keyid()`,
    `.data()`, `.output_len()` (`:521-551`), `.build(&self) -> Result<Params>` (`:564`).
- Enums: `Algorithm { Argon2d, Argon2i, Argon2id, ... }` (`src/algorithm.rs:26`),
  `Version { V0x10, V0x13 }` (`src/version.rs:8`; V0x13 is documented as default).
  Set the variant explicitly (`Algorithm::Argon2id`, `Version::V0x13`) in vault code.
- `password-hash` 0.6 traits are still re-exported (`src/lib.rs:156-157`):
  `hash_password`, `verify_password`, PHC strings — useful only if storing PHC-format hashes;
  for raw vault key derivation call `hash_password_into`.

### chacha20poly1305 0.11.0

Features: `default = ["alloc", "getrandom"]`; `arrayvec`, `bytes`, `rand_core`,
`reduced-round`, `zeroize`. Changelog 0.11.0: `aead` 0.5 → 0.6, `chacha20` 0.10,
`cipher` 0.5, `poly1305` 0.9, edition 2024, MSRV 1.85; removed `std`/`stream`.

Exports (`chacha20poly1305-0.11.0/src/lib.rs`):
`aead::{self, AeadCore, AeadInOut, Error, KeyInit, KeySizeUser, consts}`,
`XChaCha20Poly1305` / `XNonce`, `ChaCha20Poly1305` / `Nonce`.
Type aliases: `Key = Array<u8, U32>` (`:171`), `Nonce = Array<u8, U12>` (`:176`),
`XNonce = Array<u8, U24>` (`:181`), `XChaCha20Poly1305 = ChaChaPoly1305<XChaCha20, U24>` (`:192`).

Doc example (`src/lib.rs`):

```rust
use chacha20poly1305::{
    aead::{Aead, AeadCore, Generate, Key, KeyInit},
    XChaCha20Poly1305, XNonce
};
let key = Key::<XChaCha20Poly1305>::generate();
let cipher = XChaCha20Poly1305::new(&key);
let nonce = XNonce::generate(); // MUST be unique per message
let ciphertext = cipher.encrypt(&nonce, b"plaintext message".as_ref())?;
let plaintext = cipher.decrypt(&nonce, ciphertext.as_ref())?;
```

Pitfalls:
- XChaCha20 nonce is 24 bytes; key is 32 bytes; tag 16 bytes. A random nonce is safe
  only because 192-bit nonces make collision negligible; never reuse `(key, nonce)`.
  For deterministic vault chunk encryption, use a unique per-message random nonce and
  store it alongside ciphertext, or a counter scheme.
- API changed from `aead` 0.5: `Generate` is now a trait for random key/nonce generation
  (`Key::<C>::generate()`, `Nonce::generate()`). Code written for `chacha20poly1305` 0.10
  (`XNonce::from_slice(&bytes)`, `AeadInPlace` patterns) may need updates; `Array` is
  the `hybrid-array` type from `aead` 0.6.
- `zeroize` feature zeroizes internal cipher state; ciphertext/plaintext buffers and the
  key you hold are your responsibility.

## 7. keyring — Windows quirks and API drift

There are now **two generations** on crates.io: stable `keyring 4.2.0` and prerelease
`keyring 5.0.0-alpha.1`.

### 4.2.0 (stable, default feature `v1`)

`keyring-4.2.0/Cargo.toml` features:
`default = ["v1"]`;
`v1 = [apple-native-keyring-store/keychain, windows-native-keyring-store, zbus-secret-service-keyring-store]`;
plus `windows-native-keyring-store`, `apple-native-keyring-store`,
`zbus-secret-service-keyring-store`, `android-native-keyring-store`,
`dbus-secret-service-keyring-store`, `linux-keyutils-keyring-store`, `db-keystore`, `cli`.
Old 3.x names (`windows-native`, `apple-native`, `sync-secret-service`) **do not exist**
in 4.x. The `v1` module is re-exported at crate root (`src/lib.rs:41-43`).

API (`keyring-4.2.0/src/v1.rs`):
- `Entry::new(service: &str, username: &str) -> Result<Self>` (`:47`)
- `Entry::set_password(&self, password: &str) -> Result<()>` (`:74`)
- `Entry::set_secret(&self, secret: &[u8]) -> Result<()>` (`:81`)
- `Entry::get_password(&self) -> Result<String>` (`:88`)
- `Entry::get_secret(&self) -> Result<Vec<u8>>` (`:95`)
- `Entry::delete_credential(&self) -> Result<()>` (`:102`)
- `Entry::store_status() -> &'static Result<()>` (`:67`)
- On Windows the default store is `windows_native_keyring_store::Store::new()` (`src/v1.rs:112-113`),
  lazily installed once via `LazyLock` (`:107`).

Errors come from `keyring-core-1.1.0/src/error.rs:31-80`: `PlatformFailure(PlatformError)`,
`NoStorageAccess(PlatformError)`, `NoEntry`, `BadEncoding(Vec<u8>)`,
`BadDataFormat(Vec<u8>, PlatformError)`, `BadStoreFormat(String)`,
`TooLong(String, u32)`, `Invalid(String, String)`, `Ambiguous(Vec<Entry>)`,
`NoDefaultStore`, `NotSupportedByStore(String)`.

### 5.0.0-alpha.1 (prerelease)

- Owns only `keyring-core` `1.1` directly (`Cargo.toml`). With `legacy` feature it
  re-exports legacy API; without it, `pub use keyring_core::Entry` (`src/lib.rs`).
- `KNOWN_STORES = ["android", "dsecret", "keychain", "keyutils", "protected", "sample",
  "turso", "windows", "zsecret"]` (`src/lib.rs`), plus helper functions like `use_known_store`.
- Not stable; avoid for the vault unless you accept alpha churn.

### Windows quirks (source-backed)

From `windows-native-keyring-store-1.1.0` (pulled in by `keyring 4.2.0`'s `v1`):
- Each keyring entry maps to a Windows **generic credential** identified by `target_name`
  (`src/lib.rs` doc "Mapping service and user values to credentials").
- Default `target_name` = `prefix + user + delimiter + service + suffix`, defaults:
  empty prefix/suffix, delimiter `"."`. Service/user containing `"."` can collide with
  different pairs mapping to the same credential; configure the store to forbid delimiter
  in service names or use unique service strings (`src/lib.rs`).
- Default persistence of newly written credentials is `Enterprise`
  (`CredPersist::Enterprise`); override per entry with persistence modifier
  `Session`/`Local`/`Enterprise` (`src/lib.rs` doc "Persistence Type").
- **Secret size limit**: `validate_password` (`src/utils.rs:79-93`) converts the password
  to UTF-16LE and rejects blobs longer than `CRED_MAX_CREDENTIAL_BLOB_SIZE`
  (Windows SDK constant, 2560 bytes) with `Error::TooLong("password encoded as UTF-16", ...)`.
  `validate_secret` (`:96-103`) applies the same byte cap to binary secrets.
  A password therefore caps at ~1279 UTF-16 code units (non-BMP chars cost 4 bytes);
  binary blobs cap at 2560 bytes. Attribute strings also have Windows limits
  (`CRED_MAX_USERNAME_LENGTH`, `CRED_MAX_GENERIC_TARGET_NAME_LENGTH`, `CRED_MAX_STRING_LENGTH`,
  checked in `validate_attributes`, `src/utils.rs:110+`).
- Consequence: do not store a serialized keyring/vault payload as a single Windows
  password. Use binary `set_secret`/`get_secret` within 2560 bytes, or store only a
  key/wrapped key there and keep the encrypted vault on disk.
- Platform coupling: `keyring 4.2.0`'s `v1` default compiles only for macOS, Windows, or
  non-iOS/non-Android Unix (`src/v1.rs:109-129` returns `Error::Invalid("platform", ...)`
  otherwise).

## 8. totp-rs 6.0.0 — breaking `Builder` API

Features (`totp-rs-6.0.0/Cargo.toml`): `default = ["std", "migration"]`; `alloc`,
`gen_secret` (uses `rand`), `otpauth`, `qr`, `serde`, `steam`, `zeroize`, `std`.

- 6.0.0 is a major rewrite (`CHANGELOG.md`, `MIGRATION.md`): MSRV 1.88, edition 2024,
  `no_std` support, builder pattern, unified `TotpError`. `TOTP`, `TOTP::new`,
  `TOTP::new_unchecked`, `get_code`, `get_code_current` are **deprecated shims** under
  the default `migration` feature (`src/migration.rs:10-120`); they are not the API to
  build against. Disable default features or at least `migration` for new code.
- Construction: `Builder::new()` (`src/builder.rs:31`) defaults: `Algorithm::SHA1`,
  `digits: 6`, `secret: None`, `skew: 1`, `step_duration: 30`; `otpauth` adds
  `account_name: ""`, `issuer: None`. With `gen_secret` enabled, `build()` generates a
  secret if none was set; `Builder::new()` itself does not.
  `Builder::build(mut self) -> Result<Totp, TotpError>` (`src/builder.rs:157`).
  Example from README/`src/lib.rs`:

```rust
let totp = Builder::new()
    .with_secret(secret)                 // Vec<u8> / [u8; N] / raw bytes
    .with_account_name("user@example.com")
    .with_issuer(Some("AegisPQ"))
    .build()?;
let token = totp.generate_current();      // std feature
```

- `Totp` methods (`src/lib.rs`): `generate(&self, time: u64) -> Token` (`:247`),
  `generate_current(&self) -> Token` (`:289`), `check(&self, token: &str, time: u64) -> Option<u64>`
  (`:306`, returns matched step for replay prevention), `check_current(&self, token: &str) -> Option<u64>`
  (`:329`), `next_step` (`:253`), `next_step_current` (`:267`), `ttl` (`:278`),
  `to_qr_base64` (`:354`), `to_qr_png` (`:370`), `issuer()` (`:184`), `sign()` (`:238`).
  `Token` (`src/token.rs:33`) implements `Display`; use `.to_string()`.
- `Secret` (`src/secret.rs:71`): `try_from_base32(value: impl AsRef<str>) -> Result<Self, SecretParseError>`
  (`:189`), `to_base32(&self) -> String` (`:217`), `generate()` (`:164`, `gen_secret`),
  `From<Box<[u8]>>` (`:333`), `From<Vec<u8>>` (`:356`), `From<[u8; 20]>` (`:408`).
  There is **no** `Secret::Raw(&[u8])` / `Secret::Encoded(String)` enum in 6.0; pass raw
  bytes via `Builder::with_secret(...)` or build a `Secret` through `From`/`try_from_base32`.
- `zeroize` feature derives `Zeroize, ZeroizeOnDrop` on `Secret` (`src/secret.rs:70,752`);
  `Totp` itself also holds `secret`; enable `zeroize` if you keep seeds in memory.
- Exports (`src/lib.rs:91-98`): `Algorithm`, `Builder`, `TotpError`, `Secret`,
  `SecretParseError`, `Token`, and under `migration`: the deprecated aliases.

## 9. gpui-component 1.1.0 — compatibility, pros/cons vs raw gpui

From `gpui-component-1.1.0/Cargo.toml`, `README.md`, `src/lib.rs`:
- `gpui = "=0.3.0"` (optional, enabled by default feature `gpui-pre`); other deps:
  `gpui-base = "1.1.0"`, `gpui-kit-assets = "1.1.0"`, `gpui-component-macros = "1.1.0"`,
  `gpui-pre-macros = "=0.3.16"`, optional `gpui-fast = "0.1.24"`.
  Features: `default = ["gpui-pre"]`, plus `decimal`, `gpui-fast`, `inspector`, `speech`,
  `syntect`, `test-support`, and tree-sitter language features.
- Layering: `gpui-base 1.1.0` = unstyled state/behaviour/input editing engine;
  `gpui-component 1.1.0` = styled widgets on top. `gpui-component` re-exports
  `gpui_base::{Root, animation, ...}` and dozens of modules
  (`src/lib.rs`: `input`, `text`, `theme`, `dialog`, `table`, `dock`, `resizable`,
  `sidebar`, `native_menu`, `notification`, `searchable_list`, `form`, `otp_input`, ...;
  75+ components per README). README advertises WebAssembly, AccessKit, and integration testing.
- Text input is available:
  - `gpui_component::input::{Input, InputState}`; `Input::new(state: &Entity<InputState>)`
    (`gpui-component-1.1.0/src/input/input.rs:330`).
  - `InputState = gpui_base::input::InputBaseState<InputMode>` (`gpui-base-1.1.0/src/input/input/mod.rs:10`);
    `InputState::new(window: &mut Window, cx: &mut Context<Self>) -> Self`
    (`gpui-base-1.1.0/src/input/base/state.rs:16482`);
    `.masked(bool)` password mode (`:16506`); `.placeholder(impl Into<SharedString>)`
    (`:1253`); `.value(&self) -> SharedString` (`:1835`).
  - Also `OtpInput`/`OtpState` (`src/input/otp_input.rs`), `Textarea`/`TextareaState`
    (`textarea.rs:70`), `Editor`, `NumberInput`, `Search`.

Pros vs raw `gpui`:
- Ready password-masked input, OTP input, forms, dialogs, theming, accessibility —
  raw `gpui 0.3.0` has **no** text input widget and you must hand-roll editing,
  selection, IME, focus, key dispatch.
- Exact-version pin to `gpui 0.3.0` ensures compatibility with current gpui.
- Actively maintained by Longbridge (backed by a commercial product), rich component set.

Cons / risks:
- Large transitive dependency graph (`gpui-base`, assets, macros, optional `syntect`,
  tree-sitter grammars, `cpal` via speech) vs raw gpui.
- Exact `=0.3.0` pin means any `gpui` patch bump requires a matching `gpui-component`
  release; version lockstep risk.
- Extra abstraction layers (`gpui-base` dynamic event / `Component` traits) and churn
  (pre-1.0 ecosystem, `gpui-pre` naming, `gpui-fast` fork option).
- Raw `gpui` keeps dependencies minimal and control over look/feel, at the cost of
  writing and hardening your own text inputs and secret-masked fields.
- Recommendation: `gpui-component` for the vault UI if its version pin matches; keep the
  crypto/vault core UI-agnostic so the widget layer can be swapped.

---

## Top pitfalls checklist

1. **Entry point**: `gpui_platform::application().run(|cx| ...)`; `Application::new()` does not exist.
2. **Raw gpui has no text input**; either hand-roll per `examples/view_example` or use `gpui-component`'s `Input`/`InputState`.
3. **ssh-key default features** exclude `ed25519`, `rsa`, `encryption`, `mldsa*` — enable explicitly.
4. **`russh-keys` crate is stale** (ssh-key 0.6.9, no PQ); use `russh::keys` from `russh 0.67.1`.
5. **No `RsaBits`** in ssh-key 0.7.1; use bit-size `usize`.
6. **`to_openssh` needs `LineEnding` and returns `Zeroizing<String>`**; fingerprints take `HashAlg`.
7. **RNG versions**: ssh-key/russh/argon2/chacha use `rand_core` 0.10 / `getrandom`; `bip39 3.0.0` uses rand 0.8-era `rand_core` — don't mix RNG traits.
8. **bip39 `zeroize` only covers `Mnemonic`**; derived seed and passphrase need explicit zeroization.
9. **Argon2 0.6**: `simple` feature renamed `password-hash`; use `hash_password_into` for raw keys; set `Algorithm::Argon2id`, `Version::V0x13` explicitly.
10. **chacha 0.11 uses `aead` 0.6** (`Generate` trait, `Array` types); never reuse a nonce.
11. **keyring 4.x feature/API names changed** vs 3.x; Windows `v1` uses generic credentials, UTF-16 password blob capped at 2560 bytes (`TooLong`), default persistence `Enterprise`, `.` delimiter collisions possible; `5.0.0-alpha.1` is prerelease.
12. **totp-rs 6.0**: `TOTP::new`/`get_code` are deprecated migration shims; use `Builder::new()...build()`, `generate_current()`/`check_current()`, `Secret::try_from_base32`; no `Secret::Raw`/`Encoded`.
13. **PQ wire**: OpenSSH 10.6 `ssh-mldsa44-ed25519` has no `@openssh.com` suffix; old experimental keys must be regenerated. Standalone `ssh-mldsa-44/65/87` in ssh-key 0.7.1 is a different draft from the OpenSSH hybrid.
14. **gpui-component 1.1.0 pins `gpui = "=0.3.0"`**; expect lockstep upgrades and a heavier dependency tree.
