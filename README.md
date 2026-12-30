# GlassBoard (Rust + Liquid Glass UI + Gemini AI + Dimensity 7025 Ultra)

A **Rust-based Android keyboard** combining:
- Frosted dark-blue **iOS Liquid Glass** UI with **120 Hz bouncy spring popups** (key preview bubble, AI Writing Tools chip bar, Rambler pulsing voice pill)
- **Rambler voice typing** via Android `SpeechRecognizer` + Rust cleanup + optional Gemini API polish
- **AI Writing Tools** (Proofread, Professional, Casual, Concise, Emotive) powered by **your own Gemini API key**
- **MediaTek Dimensity 7025 Ultra** (`arm64-v8a`, Cortex-A78/A55, IMG BXM-8-256 GPU) optimizations

## Security: Add Your Own API Key (Never Commit!)
Add your key to `android/local.properties` (ignored by git):
```properties
GEMINI_API_KEY=your_rotated_api_key_here
```
Or pass it at runtime via `GeminiClient.saveApiKey(...)`. **No API key is hardcoded anywhere in this repository.**

## Dimensity 7025 Ultra Optimizations
- Rust `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`
- Recommended `cargo-ndk` build targeting Cortex-A78 (`arm64-v8a`):
```bash
cd core
rustup target add aarch64-linux-android
RUSTFLAGS="-C target-cpu=cortex-a78" cargo ndk -t arm64-v8a -o ../android/app/src/main/jniLibs build --release
cd ../android
./gradlew assembleRelease
```
- `GlassKeyboardView.kt`: pre-cached `LinearGradient` shaders, reusable scratch `RectF`/`Path` objects (zero per-frame heap allocations in `onDraw`), hardware layer caching, and frame-rate-aware damped springs (`LiquidGlassSpring.kt`)
- `GlassBoardService.kt`: Android 12+ `FLAG_BLUR_BEHIND` tuned to `22dp` so the IMG BXM-8-256 GPU holds steady `120 Hz` frame pacing

## Test Rust Core
```bash
cd core
cargo test
```
