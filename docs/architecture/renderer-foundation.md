# Renderer foundation

> **Note:** This is a contributor architecture note. For API and guide documentation, see the [Knave UI documentation site](https://knave-de.github.io/ui/overview/) and [`knave-renderer` on docs.rs](https://docs.rs/knave-renderer).

## Architecture

- **`knave-ui`** owns logical geometry, affine transforms, paint styles, and the ordered renderer-independent `DisplayList`. `DisplayListBuilder` captures accumulated transform and nested rectangular clip state per command.
- **`knave-renderer`** coordinates shape, image, and text GPU passes (`WgpuPainter`) in one render pass, preserving declared back-to-front visual order (while conservatively batching adjacent text whose paint bounds are disjoint).
- **Group opacity**: CSS `opacity` emits balanced `BeginOpacity` / `EndOpacity` commands. `WgpuPainter` renders each group into a transparent RGBA8 target and composites it once with premultiplied alpha so overlapping children preserve group opacity semantics.
  - Group targets are reused by nesting depth, bounded to `MAX_DEPTH` (`48`) nested layers and a `128 MiB` combined active/cache budget. A `3840x2160` RGBA8 target uses ~`31.6 MiB`, so five simultaneously nested targets exceed the budget and return `PainterError::OpacityTargetBudgetExceeded`.
- **Shapes & images**: Shapes use signed-distance rounded rectangles with fill, uniform or per-edge borders, opacity, and offset/blur/spread drop shadows. Images support `Stretch`/`Contain`/`Cover`, opacity, rounded clipping, affine transforms, device-pixel Tabler rerasterization, and a byte-budgeted (`512 MiB`) GPU texture LRU.
- **Text**: Uses Cosmic Text for font discovery, shaping, fallback, wrapping, and layout alongside Glyphon for `wgpu` glyph atlases and drawing. Layout/shaping caches are bounded (`128` entries / `4 MiB` estimated storage).
- **sRGB pipeline**: `Color` stores sRGB-encoded 8-bit channels (`to_linear_rgba` decodes for linear GPU shaders), images use sRGB textures, and `WgpuPainter::encode_targets` pairs sRGB color surfaces with Unorm text views (`paired_text_format`) so text blends in encoded sRGB space on opaque targets. Non-sRGB surface formats are rejected (`PainterError::UnsupportedOutputFormat`).
- **Clipping**: Rectangular clips are intersected in UI space and enforced with GPU scissor rectangles (rotated clips use conservative axis-aligned bounds).
- **Adapter selection**: `select_adapter` honors `WGPU_ADAPTER_NAME`, `WGPU_BACKEND`, and `WGPU_POWER_PREF`, defaults to `PowerPreference::LowPower` (preferring integrated GPUs on hybrid laptops), and falls back to compatible CPU software adapters (Mesa `llvmpipe`/`lavapipe`) when no hardware GPU is present. On Wayland, `window_gpu` tries hardware EGL on the window's display first before probing Vulkan adapters.

## Bounds and limits

- Per frame: `8,192` display commands (`PainterError::TooManyCommands`), `2,048` text runs, `512 KiB` text bytes, `256`-byte font family limit.
- Text transforms currently support translation and positive uniform scaling (`PainterError::UnsupportedTextTransform` for rotation, shear, or non-uniform scale); shapes and images support general 2D affine transforms.
- Backdrop blur, arbitrary-path clipping, and compositor animation scheduling are outside `knave-renderer`. See [Retained scene toolkit](scene-toolkit.md) for scene-level limits.

## Verification

CPU unit tests cover ordering, transforms, clips, text transform checks, and adapter scoring. GPU readback tests (`offscreen.rs`, `software_adapter.rs`, `text_timing.rs`, `visual_gallery.rs`) verify mixed primitive order, clipping, shadows, sRGB text blending, and stable instance-buffer reuse after warmup. Set `KNAVE_RENDERER_TEST_FRAME` or `KNAVE_RENDERER_GALLERY_FRAME` to save rendered PNG frames.
