# Agent Guidelines

## Git Commit Conventions

All git commit messages in this repository must strictly follow the **Conventional Commits v1.0.0** specification.

### Format
```text
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

### Types
- `feat`: A new feature
- `fix`: A bug fix
- `docs`: Documentation only changes
- `style`: Changes that do not affect the meaning of the code (white-space, formatting, etc.)
- `refactor`: A code change that neither fixes a bug nor adds a feature
- `perf`: A code change that improves performance
- `test`: Adding missing tests or correcting existing tests
- `build`: Changes that affect the build system or external dependencies
- `ci`: Changes to CI configuration files and scripts
- `chore`: Other changes that don't modify src or test files

### Guidelines
- Use the imperative present tense in the description (e.g., `feat: add ...` instead of `feat: added ...`).
- Keep the first line concise (50–72 characters).
- Include relevant context or motivations in the body when necessary.

### Workflow: `create git message` / `create git commit`
Upon the prompt `create git message` or `create git commit`, check the modified files:
- **Markdown-Only Exception**: If only Markdown files (`*.md`) were modified, do NOT execute version increment, changelog update, or version tagging. Directly stage the files (`git add -A`) and execute the commit via CLI (`git commit -m ...`) using the generated commit message (typically of type `docs`).
- **Standard Sequence** (when any code, assets, or non-Markdown files are modified):
  1. **Version Increment**: Increment the version number following Semantic Versioning across crate manifests (`crates/*/Cargo.toml`).
  2. **Changelog Update**: Update `CHANGELOG.md` according to Keep a Changelog conventions, promoting unreleased items under the new version header with the current date.
  3. **Message Generation & CLI Commit**: Generate the commit message following the format and types specified above, stage all modified and untracked files (`git add -A`), and commit them directly via CLI (`git commit`).
  4. **Version Tagging**: Create an annotated Git tag with the incremented version number (`git tag -a v<version> -m "Release v<version>"`, e.g., `git tag -a v0.31.0 -m "Release v0.31.0"`) pointing to the newly created commit so `git push --follow-tags` pushes it automatically.

### CI Pipeline Conventions
- **Markdown-Only Filter**: All CI/CD build and release workflows in `.github/workflows/` must configure `paths-ignore: ['**/*.md']` to prevent redundant builds and artifact releases when only documentation files are modified.

---

## Architectural & Code Philosophy: Pure OOP (Alan Kay & Yegor Bugayenko)

All code in this project must strictly adhere to **Pure Object-Oriented Programming (OOP)** as conceptualized by **Alan Kay** and formulated by **Yegor Bugayenko (Elegant Objects)**.

### 1. Alan Kay's Foundation
- **Messaging over Data**: Objects communicate exclusively by sending and receiving messages. Never treat objects as passive data containers.
- **Encapsulation & Local Retention**: Internal state and processes are strictly encapsulated, private, and fully concealed from other objects.
- **Late Binding**: Behavior is bound dynamically at runtime via interfaces and polymorphism, not statically or via procedural branching.

### 2. Elegant Objects Rules (Yegor Bugayenko)
- **No Getters and Setters**: Never extract data from an object to process it outside ("Tell, Don't Ask"). Objects represent living entities with behavior, not bags of data.
- **No NULL / No Half-Born Objects**: Never use, accept, or return `null` / `nullptr`. In Rust, never use `Option<T>` to represent uninitialized or half-born object states; use the Polymorphic State Pattern or Null Object pattern instead. (Technical `Option` as a return type from standard library lookup/iteration is permitted).
- **No Static Methods or Utility Classes**: No `Utils`, `Helpers`, or static procedural functions. Everything must be an instance of an object that implements an interface.
- **Immutability by Default**: Objects should be immutable whenever feasible. State transitions produce new object representations rather than mutating existing fields.
- **No Public Fields**: All attributes and state are strictly private.
- **No Type Casting or Type Inspection**: Never use `instanceof`, `dynamic_cast`, type checking, or reflection to determine behavior. Use polymorphism and method dispatch.
- **Interfaces Everywhere**: Code against clean, focused interfaces / traits. Objects must be decoupled and swappable.
- **Clean Constructors**: Primary constructors do nothing except assign arguments to internal fields. No I/O, heavy calculations, or side effects during construction.
- **Composition & Decorators**: Favor object composition and decorators over class inheritance.
- **Max 4 Encapsulated Fields per Object**: No struct or class may encapsulate more than 4 fields. If an entity requires more state, decompose it into smaller collaborating objects or decorators.
- **Small Files (Max 300 Lines) & No Single-Line Compression**: No source code file may exceed 300 lines of code. Never cram multiple statements, nested conditionals, or loops onto a single line to bypass the line limit; format methods across readable lines and split larger objects into dedicated, decoupled files instead. Verification of modified files' line counts is performed immediately after every code change. Documentation files (`*.md`) are explicitly exempt from this constraint.
- **Focused Interfaces & Atomic Tests**: Keep traits/interfaces narrow and cohesive, and write small, fast, atomic unit tests focused on a single behavior rather than monolithic multi-feature scenario scripts.
- **No "-er" in Names (Declarative Naming)**: Never name classes, structs, or traits with "-er" or "-or" agent suffixes (e.g., Manager, Controller, Helper, Handler, Renderer, Compiler, Uploader, Receiver, Bootstrapper, Player). Objects must be named as declarative nouns representing what they ARE, never procedural workers or action executors (what they DO).
- **No Generic or Vague Names (`Standard`, `Default`, `Common`, `Base`, etc.)**: Never use generic, lazy, or vague words such as `Standard`, `Default`, `Common`, `Base`, `Simple`, `Generic`, `Abstract`, or `Data` in names of project-owned classes, structs, traits, methods, or modules. Names must be specific, expressive domain nouns representing what the entity is in its model. (Required external crate traits like `std::default::Default` or `std::fmt::Display` are exempt when implementing upstream interfaces).
- **No Dead Code**: Never leave unused code or suppress dead code compiler warnings with `#[allow(dead_code)]`. If code is unneeded, delete it immediately without compromise.
- **No `is_` Prefix for Methods/Functions**: In Elegant Objects, boolean-returning methods must never be prefixed with `is_` (or `has_`). Use declarative adjectives, predicates, or nouns directly (e.g., `passable()`, `unobstructed()`, `precipice()`, `floor_contact()`, `cliff_impact()`, `crouching()`, `expanded()`, `in_zone()`, `reciprocal_to()`, `walkable_with()`).
- **Fail Fast (Never Fail Safe)**: Never swallow errors, suppress failures, or silently substitute dummy fallback values when an invalid state, contract violation, or corrupt condition occurs. Fail immediately at the earliest possible moment (e.g., via panic or error propagation) rather than masking defects with fail-safe compromises.

### 3. Avoid Deep Generic Decorator Towers (Rust Ergonomics)

Decorator composition must stay hidden behind interfaces—never leak deeply nested generic types (like `Stage<A<B<C<D<E>>>>>`) across module or subsystem boundaries. Deep generic towers break encapsulation, slow incremental builds via monomorphization bloat, inflate stack frames, and produce unreadable compiler errors.

- **Cap generic nesting (`<= 3` layers, module-internal & tests only):** Never expose nested generic decorator types in public structs, type aliases, or cross-module signatures.
- **Hide cohesive stacks in named Domain Envelopes:** Wrap an internal 2–3-layer decorator stack in a single private-field domain object implementing the same trait (e.g., `StyledHelm`, `ServerGpuChoice`, `SessionDisplay`). Never reach through `.inner().inner()` chains.
- **Use `dyn Trait` at coarse subsystem seams, never in hot loops:**
  - **Coarse boundaries (per frame, pass, or subsystem):** Assemble concrete stacks flat at the composition root and cross boundaries via `Box<dyn Trait>`, `&dyn Trait`, or `&mut dyn Trait` (`PlanetaryWorld`, `Avatar`, `ScenePass`, `PlatformSurface`, `SoundDeck`). Keep boundary traits object-safe and segregated (prefer `<= 5` methods per sub-trait).
  - **Hot inner loops (per voxel, quad, vertex, or audio sample):** Keep execution concrete and contiguous (`Brick8`, `PackedQuad`, `GreedyBrickQuads`, stack-allocated physics steps)—never dispatch `dyn Trait` per element.
- **Tell-Don't-Ask sinks for large output, immutable values for small state:** Stream large or recurring frame/mesh/audio output into reusable `&mut` sinks (`&mut dyn MeshTarget`, `&mut QuadBatch`, `&mut dyn FramePass`) instead of allocating per layer. Keep small `Copy` domain objects (`SpaceState`, `CosmicPos`, `CraftPose`) immutable and returned by value.
- **Prefer explicit pass objects over 5+ stacked decorators:** When a frame stage requires 5+ sequential transformations, model it as collaborating pass/sink objects driven in sequence rather than wrapping one type five layers deep.

**Self-Check:** Before finishing a change, inspect every new or modified `pub` struct, type alias, and signature—replace any leaked decorator nesting with a **named Domain Envelope**, a **coarse `dyn Trait` seam**, or an **explicit pass**, and verify no `dyn Trait` dispatch sits inside a per-voxel/per-vertex/per-sample loop.

---

## Domain & Decorator Map (Fast Navigation)

Full symbol-level map lives in [`docs/DOMAIN_MAP.md`](docs/DOMAIN_MAP.md) (read on demand when locating unfamiliar types). Keep `AGENTS.md` under ~16 KB so it is never truncated in agent context.

- **`crates/voxel_prism`**: Low-level voxel primitives shared across `world`, `engine`, and `shipyard` (`quad.rs`, `frame.rs`, `cell.rs`, `heading.rs`, `archetype.rs`, `coat.rs`, `sod.rs`, `hatch_pose.rs`, `medium/`, `crown.rs`, `brick/` — decouples `engine` completely from `world` simulation).
- **`crates/world`**: Coordinates & topology (`cosmic_pos.rs`, `topology/`, `planet/`), sculpted `BrickStructure` & Steiner inertia (`brick_arena/`), 3D block molds & meshes (`block/`), terrain relief, raycast, cranes & spacecraft propulsion (`relief/`), lazy trees (`tree/`), celestial Kepler/Hill bubbles (`celestial/`), segregated `PlanetaryWorld` contracts (`contracts.rs`).
- **`crates/shipyard`**: Pure-OOP compiled-in spacecraft blueprint catalog above `world` (`mcrn_dart/`, `unn_fleet/` — `McrnDartBlueprint`, `UnnVanguardBlueprint`, `UnnAscentPodBlueprint`) so ship edits never invalidate `world`, `engine`, or `sanctuary`.
- **`crates/sanctuary`**: Authoritative multiplayer host (`sanctuary_host/`, `hosted_planet.rs`, `saved_planet/`, `cohort/`), client `RemotePlanet` & smooth glide (`remote_planet/`, `glide/`, `mailbox/`), WAL chronicle & compaction (`chronicle_log.rs`, `spatial_chronicle/`), survivor/passport vaults (`survivor_ledger/`, `passport/`), P2P AEAD/SPAKE2/NAT (`seal.rs`, `wormhole/`, `nat/`, `ward/`), proximity chat (`chat_medium.rs`).
- **`crates/engine`**: Pure-`wgpu` rendering (`wgpu_backend/`), `CameraRelativePass` (`camera_relative.rs`), 8-byte `PackedQuad` & `GreedyBrickQuads` (`packed_quad.rs`, `quad_batch.rs`, `greedy_brick/`), instanced modules (`instanced_module/`), VRAM/upload budgets (`vram_ledger.rs`, `upload_ring.rs`), lighting & sky LUT (`lighting.rs`, `atmosphere_lut.rs`).
- **`crates/acoustics`**: 24 kHz real-time streaming audio deck (`deck.rs`, `voice.rs`, `sink/`, `spatial.rs`), propulsion & rain/work wave decorators (`hull_chorus.rs`, `rain_patter/`, `dig_decorators.rs`, `work_waves.rs`).
- **`crates/client`**: Session loop & headless harness (`session/`, `launch.rs`, `world_vault/`, `surface/`), avatar motor/optics/gear (`avatar/`, `attire/`, `earthworks/`, `orientation/`, `envelope/`, `phase/`, `posture/`), wheeled & 6-DOF rocket flight (`drive/`, `rayleigh_shell/`, `cosmos_scale.rs`), menus & 3D Nostromo tablets (`menu/escape_menu/`, `menu/worlds/`, `menu/portal/`, `menu/studio/`, `menu/cargo_pod/`, `menu/suit_foundry/`, `menu/solar_chart/`, `menu/orrery_hud/`), controls (`controls/`), blackbox & Polaroid (`black_box/`, `photo_plate/`), blueprints (`blueprint/`).

---

## Fast Iteration & Verification Rules

- **Direct Navigation (No Git Archeology)**: Jump directly to the target files via the Subsystem Index above (or [`docs/DOMAIN_MAP.md`](docs/DOMAIN_MAP.md) for exact symbol paths). Read only the 1–3 directly involved files and apply edits immediately without running `git log`, `git show`, or broad exploratory searches.
- **Reproduce-First Offline Test (< 60s)**: For coupled physics, raycast, or multiplayer bug reports, immediately write and run a minimal targeted reproduction test with `cargo test --offline -p <crate> <test_name> -- --nocapture` (~1s incremental build via `[profile.test] opt-level = 0`) to observe exact state transitions instead of tracing >5 files manually.
- **Windowless Headless Sessions & Blackbox Replay (`< 200ms`)**: In headless environments without `$DISPLAY` / `$WAYLAND_DISPLAY`, drive full interactive solitary or P2P multiplayer gameplay, menu clicks, and Polaroid overlays via `HeadlessSession` (`crates/client/src/session/headless/mod.rs`), construct flora-free terrain in `< 1ms` with `BiomedCubeWorld::barren(blocks)` (`crates/world/src/biome.rs`), inspect exact foot kinematics without getters via `PresenceProbe` (`avatar.report_presence(&mut probe)`), and replay player-submitted `reports/incident_*.toml` files deterministically via `IncidentReplay::from_toml` (`crates/client/src/black_box/dossier.rs`).
- **Zero Pass-Through Delegation Chains**: When an action couples inventory (`BeltSatchel` / `PalmEarthworks`) with posture or camera state (`AvatarBearing`), encapsulate the collaboration directly in `AvatarGear::dispatch_trigger` (`avatar/gear.rs`) instead of forwarding helper methods through `PlanetaryAvatar` (`avatar/mod.rs`).
- **Decoupled Voxel Bounds vs. Sculpted Mesh**: Keep `MediumShape::elevation_at` at full `GridCell::SPAN` (`0.5m`) for all vehicle and crane mediums so raycast targeting (`intercepts`), excavation (`remove_layer`), and lateral attachment (`ContactFace::classify`) remain invariant across visual mesh variations (`WheelProfile`, `CabinSeat` backrest).
- **Unified Block & World-Cube Turf Patterns**: Keep all soil clod, grass sod, and overhanging turf-rim geometry constants (`CROWN_PATTERN`, `TURF_FRINGE_PATTERN`, `FLANK_PATTERN`, `SOLE_PATTERN`) centralized in `EarthClods` (`crates/world/src/block/earth_clods.rs`) and consumed directly by `MeadowCrown` / `NaturalMeadowTarget` (`crates/world/src/mesh_target.rs`), `ReliefFacet` (`crates/world/src/relief/facet.rs`), and `ReliefWall` (`crates/world/src/relief/wall.rs`) so block and World-Cube surface changes never diverge.
- **Compact Test Workflow**: During iteration, run `./scripts/test-changed.sh` (auto-detects `cargo-nextest` failure-only mode or `cargo test -q`, runs only changed crates + transitive reverse-dependencies, skips non-Rust edits) or a targeted module filter alongside `wc -l` on modified files. Before finishing a task, run full verification: `./scripts/test-changed.sh --all`, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings`.
- **Line-Budget Headroom (< 250 Lines per File)**: Proactively split any module approaching 260–300 lines into a submodule directory (`mod.rs` + focused collaborator files) so new behavior can be added directly without iterative line-trimming passes.
