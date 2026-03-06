# `src/main.rs` - Deep Line-by-Line Explanation

This document is intended as a learning guide for your current `main.rs` implementation.

## How To Read This

1. Read the **Deep Walkthrough** first to understand architecture and data flow.
2. Then use the **Line-by-Line Map** to connect each exact source line with intent.
3. Keep this open side-by-side with `src/main.rs` while stepping through the code.

## Deep Walkthrough

### Architecture at a glance
- The program has **two backends** behind one output schema:
  - MediaPipe C API backend (primary)
  - OpenCV + TFLite backend (fallback)
- Both backends produce the same internal `Landmark` list so downstream publishing/rendering stays uniform.
- Main control flow is: parse config -> pick backend policy -> run realtime loop -> emit JSON payload every N frames.

### FFI safety model
- `#[repr(C)]` guarantees Rust structs match C memory layout.
- Raw pointers from MediaPipe are treated as borrowed views and converted to Rust slices only while valid.
- Every external allocation (`MpImage`, error strings, result structs) is explicitly released through corresponding C API calls.

### Landmark math
- Fallback path decodes 468 points from tensors and auto-detects whether coordinates are normalized or 192-space.
- Pixel coordinates are clamped to frame bounds to avoid out-of-range draw/access errors.
- Exactly 62 selected IDs are serialized to keep payload compact for server-side consumers.

### Backend policy
- `EYE_TRACKING_BACKEND=opencv`: skip MediaPipe and run fallback directly.
- `EYE_TRACKING_BACKEND=mediapipe_strict`: fail immediately if MediaPipe init fails.
- default `mediapipe`: try MediaPipe first; on error print diagnostics and run fallback.

## Line-by-Line Map

| Line | Code | Explanation |
|---:|---|---|
| 1 | `use std::env;` | Imports module items into scope so later code can reference them without full paths. |
| 2 | `use std::ffi::{CStr, CString, c_char, c_int, c_void};` | Imports module items into scope so later code can reference them without full paths. |
| 3 | `use std::fs;` | Imports module items into scope so later code can reference them without full paths. |
| 4 | `use std::io::{Read, Write};` | Imports module items into scope so later code can reference them without full paths. |
| 5 | `use std::net::TcpStream;` | Imports module items into scope so later code can reference them without full paths. |
| 6 | `use std::path::{Path, PathBuf};` | Imports module items into scope so later code can reference them without full paths. |
| 7 | `use std::ptr;` | Imports module items into scope so later code can reference them without full paths. |
| 8 | `use std::time::{Duration, SystemTime, UNIX_EPOCH};` | Imports module items into scope so later code can reference them without full paths. |
| 9 | `` | Blank line used to visually separate logical units for readability. |
| 10 | `use anyhow::{Context, Result, bail};` | Imports module items into scope so later code can reference them without full paths. |
| 11 | `use libloading::Library;` | Imports module items into scope so later code can reference them without full paths. |
| 12 | `use opencv::{` | Imports module items into scope so later code can reference them without full paths. |
| 13 | `    core::{self, Mat, Point, Rect, Scalar, Size, Vector},` | Continues the surrounding multi-line statement/expression. |
| 14 | `    dnn, highgui, imgproc, objdetect,` | Continues the surrounding multi-line statement/expression. |
| 15 | `    prelude::*,` | Continues the surrounding multi-line statement/expression. |
| 16 | `    videoio,` | Continues the surrounding multi-line statement/expression. |
| 17 | `};` | Ends a block expression and yields its final value. |
| 18 | `` | Blank line used to visually separate logical units for readability. |
| 19 | `const FEATURE_62_INDICES: [usize; 62] = [` | Declares the exact 62 landmark IDs that are exported to JSON and drawn in preview. |
| 20 | `    33, 160, 158, 133, 153, 144, 163, 7, 246, 161, 159, 157, 173, 155, 362, 385, 387, 263, 373,` | Continues the surrounding multi-line statement/expression. |
| 21 | `    380, 381, 382, 398, 384, 386, 388, 466, 249, 1, 2, 98, 327, 168, 197, 195, 5, 4, 45, 275, 440,` | Continues the surrounding multi-line statement/expression. |
| 22 | `    344, 6, 61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291, 308, 324, 318, 402, 317, 14, 87,` | Continues the surrounding multi-line statement/expression. |
| 23 | `    178, 88,` | Continues the surrounding multi-line statement/expression. |
| 24 | `];` | Continues the surrounding multi-line statement/expression. |
| 25 | `` | Blank line used to visually separate logical units for readability. |
| 26 | `const MP_RUNNING_MODE_IMAGE: i32 = 1;` | Declares MediaPipe C API numeric constants used when constructing runtime options. |
| 27 | `const MP_IMAGE_FORMAT_SRGB: i32 = 1;` | Declares MediaPipe C API numeric constants used when constructing runtime options. |
| 28 | `const MP_DELEGATE_CPU: i32 = 0;` | Declares MediaPipe C API numeric constants used when constructing runtime options. |
| 29 | `const MP_DELEGATE_GPU: i32 = 1;` | Declares MediaPipe C API numeric constants used when constructing runtime options. |
| 30 | `` | Blank line used to visually separate logical units for readability. |
| 31 | `#[derive(Clone, Copy, Debug)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 32 | `struct Landmark {` | Defines the unified internal landmark shape used by both backends and payload builder. |
| 33 | `    x: f32,` | Continues the surrounding multi-line statement/expression. |
| 34 | `    y: f32,` | Continues the surrounding multi-line statement/expression. |
| 35 | `    z: f32,` | Continues the surrounding multi-line statement/expression. |
| 36 | `    px: i32,` | Continues the surrounding multi-line statement/expression. |
| 37 | `    py: i32,` | Continues the surrounding multi-line statement/expression. |
| 38 | `}` | Closes the current lexical block/scope. |
| 39 | `` | Blank line used to visually separate logical units for readability. |
| 40 | `#[derive(Clone, Debug)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 41 | `struct RunConfig {` | Defines runtime configuration resolved from environment variables at startup. |
| 42 | `    show_stdout: bool,` | Continues the surrounding multi-line statement/expression. |
| 43 | `    server_url: Option<String>,` | Continues the surrounding multi-line statement/expression. |
| 44 | `    send_every_n: usize,` | Continues the surrounding multi-line statement/expression. |
| 45 | `    http_timeout_ms: u64,` | Continues the surrounding multi-line statement/expression. |
| 46 | `    camera_index: i32,` | Continues the surrounding multi-line statement/expression. |
| 47 | `}` | Closes the current lexical block/scope. |
| 48 | `` | Blank line used to visually separate logical units for readability. |
| 49 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 50 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 51 | `struct BaseOptionsC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 52 | `    model_asset_buffer: *const c_char,` | Continues the surrounding multi-line statement/expression. |
| 53 | `    model_asset_buffer_count: u32,` | Continues the surrounding multi-line statement/expression. |
| 54 | `    model_asset_path: *const c_char,` | Continues the surrounding multi-line statement/expression. |
| 55 | `    delegate: c_int,` | Continues the surrounding multi-line statement/expression. |
| 56 | `}` | Closes the current lexical block/scope. |
| 57 | `` | Blank line used to visually separate logical units for readability. |
| 58 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 59 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 60 | `struct NormalizedLandmarkC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 61 | `    x: f32,` | Continues the surrounding multi-line statement/expression. |
| 62 | `    y: f32,` | Continues the surrounding multi-line statement/expression. |
| 63 | `    z: f32,` | Continues the surrounding multi-line statement/expression. |
| 64 | `    has_visibility: bool,` | Continues the surrounding multi-line statement/expression. |
| 65 | `    visibility: f32,` | Continues the surrounding multi-line statement/expression. |
| 66 | `    has_presence: bool,` | Continues the surrounding multi-line statement/expression. |
| 67 | `    presence: f32,` | Continues the surrounding multi-line statement/expression. |
| 68 | `    name: *const c_char,` | Continues the surrounding multi-line statement/expression. |
| 69 | `}` | Closes the current lexical block/scope. |
| 70 | `` | Blank line used to visually separate logical units for readability. |
| 71 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 72 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 73 | `struct NormalizedLandmarksC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 74 | `    landmarks: *const NormalizedLandmarkC,` | Continues the surrounding multi-line statement/expression. |
| 75 | `    landmarks_count: u32,` | Continues the surrounding multi-line statement/expression. |
| 76 | `}` | Closes the current lexical block/scope. |
| 77 | `` | Blank line used to visually separate logical units for readability. |
| 78 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 79 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 80 | `struct CategoryC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 81 | `    index: c_int,` | Continues the surrounding multi-line statement/expression. |
| 82 | `    score: f32,` | Continues the surrounding multi-line statement/expression. |
| 83 | `    category_name: *const c_char,` | Continues the surrounding multi-line statement/expression. |
| 84 | `    display_name: *const c_char,` | Continues the surrounding multi-line statement/expression. |
| 85 | `}` | Closes the current lexical block/scope. |
| 86 | `` | Blank line used to visually separate logical units for readability. |
| 87 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 88 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 89 | `struct CategoriesC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 90 | `    categories: *const CategoryC,` | Continues the surrounding multi-line statement/expression. |
| 91 | `    categories_count: u32,` | Continues the surrounding multi-line statement/expression. |
| 92 | `}` | Closes the current lexical block/scope. |
| 93 | `` | Blank line used to visually separate logical units for readability. |
| 94 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 95 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 96 | `struct MatrixC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 97 | `    rows: u32,` | Continues the surrounding multi-line statement/expression. |
| 98 | `    cols: u32,` | Continues the surrounding multi-line statement/expression. |
| 99 | `    data: *const f32,` | Continues the surrounding multi-line statement/expression. |
| 100 | `}` | Closes the current lexical block/scope. |
| 101 | `` | Blank line used to visually separate logical units for readability. |
| 102 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 103 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 104 | `struct FaceLandmarkerResultC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 105 | `    face_landmarks: *const NormalizedLandmarksC,` | Continues the surrounding multi-line statement/expression. |
| 106 | `    face_landmarks_count: u32,` | Continues the surrounding multi-line statement/expression. |
| 107 | `    face_blendshapes: *const CategoriesC,` | Continues the surrounding multi-line statement/expression. |
| 108 | `    face_blendshapes_count: u32,` | Continues the surrounding multi-line statement/expression. |
| 109 | `    facial_transformation_matrixes: *const MatrixC,` | Continues the surrounding multi-line statement/expression. |
| 110 | `    facial_transformation_matrixes_count: u32,` | Continues the surrounding multi-line statement/expression. |
| 111 | `}` | Closes the current lexical block/scope. |
| 112 | `` | Blank line used to visually separate logical units for readability. |
| 113 | `type FaceResultCallback =` | Continues the surrounding multi-line statement/expression. |
| 114 | `    Option<unsafe extern "C" fn(c_int, *const FaceLandmarkerResultC, *mut c_void, i64)>;` | Uses unsafe operation where caller must uphold FFI/memory validity guarantees. |
| 115 | `` | Blank line used to visually separate logical units for readability. |
| 116 | `#[repr(C)]` | Forces C ABI-compatible field layout so FFI structs are binary-compatible with MediaPipe. |
| 117 | `#[derive(Clone, Copy)]` | Asks the compiler to auto-implement standard traits required by usage sites. |
| 118 | `struct FaceLandmarkerOptionsC {` | Declares a C-facing struct mirror for MediaPipe task options/results. |
| 119 | `    base_options: BaseOptionsC,` | Continues the surrounding multi-line statement/expression. |
| 120 | `    running_mode: c_int,` | Continues the surrounding multi-line statement/expression. |
| 121 | `    num_faces: c_int,` | Continues the surrounding multi-line statement/expression. |
| 122 | `    min_face_detection_confidence: f32,` | Continues the surrounding multi-line statement/expression. |
| 123 | `    min_face_presence_confidence: f32,` | Continues the surrounding multi-line statement/expression. |
| 124 | `    min_tracking_confidence: f32,` | Continues the surrounding multi-line statement/expression. |
| 125 | `    output_face_blendshapes: bool,` | Continues the surrounding multi-line statement/expression. |
| 126 | `    output_facial_transformation_matrixes: bool,` | Continues the surrounding multi-line statement/expression. |
| 127 | `    result_callback: FaceResultCallback,` | Continues the surrounding multi-line statement/expression. |
| 128 | `}` | Closes the current lexical block/scope. |
| 129 | `` | Blank line used to visually separate logical units for readability. |
| 130 | `type MpErrorFreeFn = unsafe extern "C" fn(*mut c_void);` | Defines an exact function-pointer signature for a dynamically loaded MediaPipe symbol. |
| 131 | `type MpImageCreateFromUint8DataFn = unsafe extern "C" fn(` | Defines an exact function-pointer signature for a dynamically loaded MediaPipe symbol. |
| 132 | `    c_int,` | Continues the surrounding multi-line statement/expression. |
| 133 | `    c_int,` | Continues the surrounding multi-line statement/expression. |
| 134 | `    c_int,` | Continues the surrounding multi-line statement/expression. |
| 135 | `    *const u8,` | Continues the surrounding multi-line statement/expression. |
| 136 | `    c_int,` | Continues the surrounding multi-line statement/expression. |
| 137 | `    *mut *mut c_void,` | Continues the surrounding multi-line statement/expression. |
| 138 | `    *mut *mut c_char,` | Continues the surrounding multi-line statement/expression. |
| 139 | `) -> c_int;` | Continues the surrounding multi-line statement/expression. |
| 140 | `type MpImageFreeFn = unsafe extern "C" fn(*mut c_void);` | Defines an exact function-pointer signature for a dynamically loaded MediaPipe symbol. |
| 141 | `type MpFaceLandmarkerCreateFn = unsafe extern "C" fn(` | Defines an exact function-pointer signature for a dynamically loaded MediaPipe symbol. |
| 142 | `    *const FaceLandmarkerOptionsC,` | Continues the surrounding multi-line statement/expression. |
| 143 | `    *mut *mut c_void,` | Continues the surrounding multi-line statement/expression. |
| 144 | `    *mut *mut c_char,` | Continues the surrounding multi-line statement/expression. |
| 145 | `) -> c_int;` | Continues the surrounding multi-line statement/expression. |
| 146 | `type MpFaceLandmarkerDetectImageFn = unsafe extern "C" fn(` | Defines an exact function-pointer signature for a dynamically loaded MediaPipe symbol. |
| 147 | `    *mut c_void,` | Continues the surrounding multi-line statement/expression. |
| 148 | `    *mut c_void,` | Continues the surrounding multi-line statement/expression. |
| 149 | `    *const c_void,` | Continues the surrounding multi-line statement/expression. |
| 150 | `    *mut FaceLandmarkerResultC,` | Continues the surrounding multi-line statement/expression. |
| 151 | `    *mut *mut c_char,` | Continues the surrounding multi-line statement/expression. |
| 152 | `) -> c_int;` | Continues the surrounding multi-line statement/expression. |
| 153 | `type MpFaceLandmarkerCloseResultFn = unsafe extern "C" fn(*mut FaceLandmarkerResultC);` | Defines an exact function-pointer signature for a dynamically loaded MediaPipe symbol. |
| 154 | `type MpFaceLandmarkerCloseFn = unsafe extern "C" fn(*mut c_void, *mut *mut c_char) -> c_int;` | Defines an exact function-pointer signature for a dynamically loaded MediaPipe symbol. |
| 155 | `` | Blank line used to visually separate logical units for readability. |
| 156 | `struct MediaPipeApi {` | Holds loaded MediaPipe function pointers and the library handle that owns symbol lifetime. |
| 157 | `    _lib: Library,` | Continues the surrounding multi-line statement/expression. |
| 158 | `    mp_error_free: MpErrorFreeFn,` | Continues the surrounding multi-line statement/expression. |
| 159 | `    mp_image_create_from_uint8: MpImageCreateFromUint8DataFn,` | Continues the surrounding multi-line statement/expression. |
| 160 | `    mp_image_free: MpImageFreeFn,` | Continues the surrounding multi-line statement/expression. |
| 161 | `    mp_face_landmarker_create: MpFaceLandmarkerCreateFn,` | Continues the surrounding multi-line statement/expression. |
| 162 | `    mp_face_landmarker_detect_image: MpFaceLandmarkerDetectImageFn,` | Continues the surrounding multi-line statement/expression. |
| 163 | `    mp_face_landmarker_close_result: MpFaceLandmarkerCloseResultFn,` | Continues the surrounding multi-line statement/expression. |
| 164 | `    mp_face_landmarker_close: MpFaceLandmarkerCloseFn,` | Continues the surrounding multi-line statement/expression. |
| 165 | `}` | Closes the current lexical block/scope. |
| 166 | `` | Blank line used to visually separate logical units for readability. |
| 167 | `struct MediaPipeLandmarker {` | Owns the runtime MediaPipe landmarker handle plus API dispatch table. |
| 168 | `    api: MediaPipeApi,` | Continues the surrounding multi-line statement/expression. |
| 169 | `    handle: *mut c_void,` | Continues the surrounding multi-line statement/expression. |
| 170 | `}` | Closes the current lexical block/scope. |
| 171 | `` | Blank line used to visually separate logical units for readability. |
| 172 | `fn env_bool(name: &str, default: bool) -> bool {` | Parses boolean environment values with multiple accepted string representations. |
| 173 | `    match env::var(name).ok().as_deref() {` | Starts pattern matching to handle multiple result shapes explicitly. |
| 174 | `        Some("1") \| Some("true") \| Some("TRUE") \| Some("yes") \| Some("YES") => true,` | Continues the surrounding multi-line statement/expression. |
| 175 | `        Some("0") \| Some("false") \| Some("FALSE") \| Some("no") \| Some("NO") => false,` | Continues the surrounding multi-line statement/expression. |
| 176 | `        _ => default,` | Continues the surrounding multi-line statement/expression. |
| 177 | `    }` | Closes the current lexical block/scope. |
| 178 | `}` | Closes the current lexical block/scope. |
| 179 | `` | Blank line used to visually separate logical units for readability. |
| 180 | `fn env_usize(name: &str, default: usize) -> usize {` | Parses numeric environment values safely, falling back to defaults on missing/invalid input. |
| 181 | `    env::var(name)` | Continues the surrounding multi-line statement/expression. |
| 182 | `        .ok()` | Continues the surrounding multi-line statement/expression. |
| 183 | `        .and_then(\|v\| v.parse::<usize>().ok())` | Continues the surrounding multi-line statement/expression. |
| 184 | `        .filter(\|v\| *v > 0)` | Continues the surrounding multi-line statement/expression. |
| 185 | `        .unwrap_or(default)` | Continues the surrounding multi-line statement/expression. |
| 186 | `}` | Closes the current lexical block/scope. |
| 187 | `` | Blank line used to visually separate logical units for readability. |
| 188 | `fn env_i32(name: &str, default: i32) -> i32 {` | Parses numeric environment values safely, falling back to defaults on missing/invalid input. |
| 189 | `    env::var(name)` | Continues the surrounding multi-line statement/expression. |
| 190 | `        .ok()` | Continues the surrounding multi-line statement/expression. |
| 191 | `        .and_then(\|v\| v.parse::<i32>().ok())` | Continues the surrounding multi-line statement/expression. |
| 192 | `        .unwrap_or(default)` | Continues the surrounding multi-line statement/expression. |
| 193 | `}` | Closes the current lexical block/scope. |
| 194 | `` | Blank line used to visually separate logical units for readability. |
| 195 | `fn env_u64(name: &str, default: u64) -> u64 {` | Parses numeric environment values safely, falling back to defaults on missing/invalid input. |
| 196 | `    env::var(name)` | Continues the surrounding multi-line statement/expression. |
| 197 | `        .ok()` | Continues the surrounding multi-line statement/expression. |
| 198 | `        .and_then(\|v\| v.parse::<u64>().ok())` | Continues the surrounding multi-line statement/expression. |
| 199 | `        .unwrap_or(default)` | Continues the surrounding multi-line statement/expression. |
| 200 | `}` | Closes the current lexical block/scope. |
| 201 | `` | Blank line used to visually separate logical units for readability. |
| 202 | `fn first_existing(paths: &[&str]) -> Option<PathBuf> {` | Returns the first existing path candidate; used for model/cascade discovery. |
| 203 | `    paths` | Continues the surrounding multi-line statement/expression. |
| 204 | `        .iter()` | Continues the surrounding multi-line statement/expression. |
| 205 | `        .map(Path::new)` | Continues the surrounding multi-line statement/expression. |
| 206 | `        .find(\|p\| p.exists())` | Continues the surrounding multi-line statement/expression. |
| 207 | `        .map(Path::to_path_buf)` | Continues the surrounding multi-line statement/expression. |
| 208 | `}` | Closes the current lexical block/scope. |
| 209 | `` | Blank line used to visually separate logical units for readability. |
| 210 | `fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {` | Appends a path only if not already present to avoid duplicate probing work. |
| 211 | `    if !paths.contains(&path) {` | Begins conditional branching based on runtime state. |
| 212 | `        paths.push(path);` | Continues the surrounding multi-line statement/expression. |
| 213 | `    }` | Closes the current lexical block/scope. |
| 214 | `}` | Closes the current lexical block/scope. |
| 215 | `` | Blank line used to visually separate logical units for readability. |
| 216 | `fn add_venv_mediapipe_candidates(base_venv: &Path, paths: &mut Vec<PathBuf>) {` | Adds likely site-packages paths for multiple Python versions under a venv root. |
| 217 | `    for py_ver in ["3.13", "3.12", "3.11", "3.10", "3.9"] {` | Begins iteration over items/range to process repeated elements. |
| 218 | `        push_unique_path(` | Continues the surrounding multi-line statement/expression. |
| 219 | `            paths,` | Continues the surrounding multi-line statement/expression. |
| 220 | `            base_venv` | Continues the surrounding multi-line statement/expression. |
| 221 | `                .join("lib")` | Continues the surrounding multi-line statement/expression. |
| 222 | `                .join(format!("python{py_ver}"))` | Continues the surrounding multi-line statement/expression. |
| 223 | `                .join("site-packages/mediapipe/tasks/c/libmediapipe.dylib"),` | Continues the surrounding multi-line statement/expression. |
| 224 | `        );` | Continues the surrounding multi-line statement/expression. |
| 225 | `    }` | Closes the current lexical block/scope. |
| 226 | `}` | Closes the current lexical block/scope. |
| 227 | `` | Blank line used to visually separate logical units for readability. |
| 228 | `fn mediapipe_delegate_candidates() -> Vec<i32> {` | Builds delegate trial order from environment policy (`cpu`/`gpu`/`auto`/raw int). |
| 229 | `    let spec = env::var("EYE_TRACKING_MEDIAPIPE_DELEGATE")` | Introduces a local variable binding for this scope. |
| 230 | `        .unwrap_or_else(\|_\| "auto".to_string())` | Continues the surrounding multi-line statement/expression. |
| 231 | `        .to_ascii_lowercase();` | Continues the surrounding multi-line statement/expression. |
| 232 | `` | Blank line used to visually separate logical units for readability. |
| 233 | `    match spec.as_str() {` | Starts pattern matching to handle multiple result shapes explicitly. |
| 234 | `        "cpu" => vec![MP_DELEGATE_CPU],` | Continues the surrounding multi-line statement/expression. |
| 235 | `        "gpu" => vec![MP_DELEGATE_GPU],` | Continues the surrounding multi-line statement/expression. |
| 236 | `        "auto" \| "try_all" => vec![MP_DELEGATE_CPU, MP_DELEGATE_GPU],` | Continues the surrounding multi-line statement/expression. |
| 237 | `        _ => match spec.parse::<i32>() {` | Continues the surrounding multi-line statement/expression. |
| 238 | `            Ok(v) => vec![v],` | Continues the surrounding multi-line statement/expression. |
| 239 | `            Err(_) => vec![MP_DELEGATE_CPU, MP_DELEGATE_GPU],` | Continues the surrounding multi-line statement/expression. |
| 240 | `        },` | Continues the surrounding multi-line statement/expression. |
| 241 | `    }` | Closes the current lexical block/scope. |
| 242 | `}` | Closes the current lexical block/scope. |
| 243 | `` | Blank line used to visually separate logical units for readability. |
| 244 | `fn now_ms() -> u128 {` | Computes current epoch milliseconds for payload timestamps. |
| 245 | `    SystemTime::now()` | Continues the surrounding multi-line statement/expression. |
| 246 | `        .duration_since(UNIX_EPOCH)` | Continues the surrounding multi-line statement/expression. |
| 247 | `        .unwrap_or_default()` | Continues the surrounding multi-line statement/expression. |
| 248 | `        .as_millis()` | Continues the surrounding multi-line statement/expression. |
| 249 | `}` | Closes the current lexical block/scope. |
| 250 | `` | Blank line used to visually separate logical units for readability. |
| 251 | `fn largest_rect(rects: &Vector<Rect>) -> Option<Rect> {` | Selects the largest detected face rectangle to stabilize single-face tracking behavior. |
| 252 | `    let mut best: Option<Rect> = None;` | Introduces a local variable binding for this scope. |
| 253 | `    let mut best_area = 0_i64;` | Introduces a local variable binding for this scope. |
| 254 | `    for rect in rects {` | Begins iteration over items/range to process repeated elements. |
| 255 | `        let area = i64::from(rect.width) * i64::from(rect.height);` | Introduces a local variable binding for this scope. |
| 256 | `        if area > best_area {` | Begins conditional branching based on runtime state. |
| 257 | `            best_area = area;` | Continues the surrounding multi-line statement/expression. |
| 258 | `            best = Some(rect);` | Continues the surrounding multi-line statement/expression. |
| 259 | `        }` | Closes the current lexical block/scope. |
| 260 | `    }` | Closes the current lexical block/scope. |
| 261 | `    best` | Continues the surrounding multi-line statement/expression. |
| 262 | `}` | Closes the current lexical block/scope. |
| 263 | `` | Blank line used to visually separate logical units for readability. |
| 264 | `fn clamp_rect(mut r: Rect, frame_w: i32, frame_h: i32) -> Rect {` | Clamps a rectangle to frame bounds and enforces minimum 1x1 size. |
| 265 | `    if r.x < 0 {` | Begins conditional branching based on runtime state. |
| 266 | `        r.width += r.x;` | Continues the surrounding multi-line statement/expression. |
| 267 | `        r.x = 0;` | Continues the surrounding multi-line statement/expression. |
| 268 | `    }` | Closes the current lexical block/scope. |
| 269 | `    if r.y < 0 {` | Begins conditional branching based on runtime state. |
| 270 | `        r.height += r.y;` | Continues the surrounding multi-line statement/expression. |
| 271 | `        r.y = 0;` | Continues the surrounding multi-line statement/expression. |
| 272 | `    }` | Closes the current lexical block/scope. |
| 273 | `    if r.x + r.width > frame_w {` | Begins conditional branching based on runtime state. |
| 274 | `        r.width = frame_w - r.x;` | Continues the surrounding multi-line statement/expression. |
| 275 | `    }` | Closes the current lexical block/scope. |
| 276 | `    if r.y + r.height > frame_h {` | Begins conditional branching based on runtime state. |
| 277 | `        r.height = frame_h - r.y;` | Continues the surrounding multi-line statement/expression. |
| 278 | `    }` | Closes the current lexical block/scope. |
| 279 | `    if r.width < 1 {` | Begins conditional branching based on runtime state. |
| 280 | `        r.width = 1;` | Continues the surrounding multi-line statement/expression. |
| 281 | `    }` | Closes the current lexical block/scope. |
| 282 | `    if r.height < 1 {` | Begins conditional branching based on runtime state. |
| 283 | `        r.height = 1;` | Continues the surrounding multi-line statement/expression. |
| 284 | `    }` | Closes the current lexical block/scope. |
| 285 | `    r` | Continues the surrounding multi-line statement/expression. |
| 286 | `}` | Closes the current lexical block/scope. |
| 287 | `` | Blank line used to visually separate logical units for readability. |
| 288 | `fn expanded_square_rect(face: Rect, frame_w: i32, frame_h: i32, scale: f32) -> Rect {` | Creates a centered square ROI around detected face with configurable scale margin. |
| 289 | `    let cx = face.x as f32 + face.width as f32 * 0.5;` | Introduces a local variable binding for this scope. |
| 290 | `    let cy = face.y as f32 + face.height as f32 * 0.5;` | Introduces a local variable binding for this scope. |
| 291 | `    let side = (face.width.max(face.height) as f32 * scale).round() as i32;` | Introduces a local variable binding for this scope. |
| 292 | `    let side = side.max(1);` | Introduces a local variable binding for this scope. |
| 293 | `    let x = (cx.round() as i32) - side / 2;` | Introduces a local variable binding for this scope. |
| 294 | `    let y = (cy.round() as i32) - side / 2;` | Introduces a local variable binding for this scope. |
| 295 | `    clamp_rect(Rect::new(x, y, side, side), frame_w, frame_h)` | Continues the surrounding multi-line statement/expression. |
| 296 | `}` | Closes the current lexical block/scope. |
| 297 | `` | Blank line used to visually separate logical units for readability. |
| 298 | `fn decode_468_landmarks(` | Decodes fallback DNN outputs into 468 normalized + pixel landmarks in full-frame coordinates. |
| 299 | `    outs: &Vector<Mat>,` | Continues the surrounding multi-line statement/expression. |
| 300 | `    roi: Rect,` | Continues the surrounding multi-line statement/expression. |
| 301 | `    frame_w: i32,` | Continues the surrounding multi-line statement/expression. |
| 302 | `    frame_h: i32,` | Continues the surrounding multi-line statement/expression. |
| 303 | `) -> Result<Vec<Landmark>> {` | Continues the surrounding multi-line statement/expression. |
| 304 | `    let mut chosen: Option<Vec<f32>> = None;` | Introduces a local variable binding for this scope. |
| 305 | `    for out in outs {` | Begins iteration over items/range to process repeated elements. |
| 306 | `        if out.typ() != core::CV_32F {` | Begins conditional branching based on runtime state. |
| 307 | `            continue;` | Continues the surrounding multi-line statement/expression. |
| 308 | `        }` | Closes the current lexical block/scope. |
| 309 | `        let data = out.data_typed::<f32>()?;` | Introduces a local variable binding for this scope. |
| 310 | `        if data.len() >= 468 * 3 {` | Begins conditional branching based on runtime state. |
| 311 | `            chosen = Some(data.to_vec());` | Continues the surrounding multi-line statement/expression. |
| 312 | `            break;` | Continues the surrounding multi-line statement/expression. |
| 313 | `        }` | Closes the current lexical block/scope. |
| 314 | `    }` | Closes the current lexical block/scope. |
| 315 | `` | Blank line used to visually separate logical units for readability. |
| 316 | `    let data = chosen.context("No usable landmark output tensor from face_landmark.tflite")?;` | Introduces a local variable binding for this scope. |
| 317 | `` | Blank line used to visually separate logical units for readability. |
| 318 | `    let mut max_abs_xy = 0.0_f32;` | Introduces a local variable binding for this scope. |
| 319 | `    for i in 0..468 {` | Begins iteration over items/range to process repeated elements. |
| 320 | `        max_abs_xy = max_abs_xy.max(data[i * 3].abs()).max(data[i * 3 + 1].abs());` | Continues the surrounding multi-line statement/expression. |
| 321 | `    }` | Closes the current lexical block/scope. |
| 322 | `` | Blank line used to visually separate logical units for readability. |
| 323 | `    let coord_scale = if max_abs_xy <= 2.0 { 1.0 } else { 192.0 };` | Introduces a local variable binding for this scope. |
| 324 | `` | Blank line used to visually separate logical units for readability. |
| 325 | `    let mut landmarks = Vec::with_capacity(468);` | Introduces a local variable binding for this scope. |
| 326 | `    for i in 0..468 {` | Begins iteration over items/range to process repeated elements. |
| 327 | `        let x_norm = data[i * 3] / coord_scale;` | Introduces a local variable binding for this scope. |
| 328 | `        let y_norm = data[i * 3 + 1] / coord_scale;` | Introduces a local variable binding for this scope. |
| 329 | `        let z_norm = data[i * 3 + 2] / coord_scale;` | Introduces a local variable binding for this scope. |
| 330 | `` | Blank line used to visually separate logical units for readability. |
| 331 | `        let px = (roi.x as f32 + x_norm * roi.width as f32).round() as i32;` | Introduces a local variable binding for this scope. |
| 332 | `        let py = (roi.y as f32 + y_norm * roi.height as f32).round() as i32;` | Introduces a local variable binding for this scope. |
| 333 | `        let px = px.clamp(0, frame_w.saturating_sub(1));` | Introduces a local variable binding for this scope. |
| 334 | `        let py = py.clamp(0, frame_h.saturating_sub(1));` | Introduces a local variable binding for this scope. |
| 335 | `` | Blank line used to visually separate logical units for readability. |
| 336 | `        landmarks.push(Landmark {` | Continues the surrounding multi-line statement/expression. |
| 337 | `            x: x_norm,` | Continues the surrounding multi-line statement/expression. |
| 338 | `            y: y_norm,` | Continues the surrounding multi-line statement/expression. |
| 339 | `            z: z_norm,` | Continues the surrounding multi-line statement/expression. |
| 340 | `            px,` | Continues the surrounding multi-line statement/expression. |
| 341 | `            py,` | Continues the surrounding multi-line statement/expression. |
| 342 | `        });` | Continues the surrounding multi-line statement/expression. |
| 343 | `    }` | Closes the current lexical block/scope. |
| 344 | `    Ok(landmarks)` | Continues the surrounding multi-line statement/expression. |
| 345 | `}` | Closes the current lexical block/scope. |
| 346 | `` | Blank line used to visually separate logical units for readability. |
| 347 | `fn build_payload_json(` | Builds compact JSON payload manually for performance and dependency simplicity. |
| 348 | `    frame_id: u64,` | Continues the surrounding multi-line statement/expression. |
| 349 | `    detected: bool,` | Continues the surrounding multi-line statement/expression. |
| 350 | `    img_w: i32,` | Continues the surrounding multi-line statement/expression. |
| 351 | `    img_h: i32,` | Continues the surrounding multi-line statement/expression. |
| 352 | `    landmarks: &[Landmark],` | Continues the surrounding multi-line statement/expression. |
| 353 | `) -> String {` | Continues the surrounding multi-line statement/expression. |
| 354 | `    let mut out = String::with_capacity(4096);` | Introduces a local variable binding for this scope. |
| 355 | `    out.push('{');` | Continues the surrounding multi-line statement/expression. |
| 356 | `` | Blank line used to visually separate logical units for readability. |
| 357 | `    if !detected \|\| landmarks.is_empty() {` | Begins conditional branching based on runtime state. |
| 358 | `        out.push_str(&format!(` | Continues the surrounding multi-line statement/expression. |
| 359 | `            "\"frame_id\":{},\"timestamp_ms\":{},\"detected\":false,\"image_width\":{},\"image_height\":{},\"landmark_count\":0,\"feature_count\":0,\"features\":[]",` | Continues the surrounding multi-line statement/expression. |
| 360 | `            frame_id,` | Continues the surrounding multi-line statement/expression. |
| 361 | `            now_ms(),` | Continues the surrounding multi-line statement/expression. |
| 362 | `            img_w,` | Continues the surrounding multi-line statement/expression. |
| 363 | `            img_h` | Continues the surrounding multi-line statement/expression. |
| 364 | `        ));` | Continues the surrounding multi-line statement/expression. |
| 365 | `        out.push('}');` | Continues the surrounding multi-line statement/expression. |
| 366 | `        return out;` | Returns from the current function immediately. |
| 367 | `    }` | Closes the current lexical block/scope. |
| 368 | `` | Blank line used to visually separate logical units for readability. |
| 369 | `    out.push_str(&format!(` | Continues the surrounding multi-line statement/expression. |
| 370 | `        "\"frame_id\":{},\"timestamp_ms\":{},\"detected\":true,\"image_width\":{},\"image_height\":{},\"landmark_count\":{},\"feature_count\":{},\"features\":[",` | Continues the surrounding multi-line statement/expression. |
| 371 | `        frame_id,` | Continues the surrounding multi-line statement/expression. |
| 372 | `        now_ms(),` | Continues the surrounding multi-line statement/expression. |
| 373 | `        img_w,` | Continues the surrounding multi-line statement/expression. |
| 374 | `        img_h,` | Continues the surrounding multi-line statement/expression. |
| 375 | `        landmarks.len(),` | Continues the surrounding multi-line statement/expression. |
| 376 | `        FEATURE_62_INDICES.len()` | Continues the surrounding multi-line statement/expression. |
| 377 | `    ));` | Continues the surrounding multi-line statement/expression. |
| 378 | `` | Blank line used to visually separate logical units for readability. |
| 379 | `    for (i, idx) in FEATURE_62_INDICES.iter().enumerate() {` | Begins iteration over items/range to process repeated elements. |
| 380 | `        if i > 0 {` | Begins conditional branching based on runtime state. |
| 381 | `            out.push(',');` | Continues the surrounding multi-line statement/expression. |
| 382 | `        }` | Closes the current lexical block/scope. |
| 383 | `        if let Some(lm) = landmarks.get(*idx) {` | Begins conditional branching based on runtime state. |
| 384 | `            out.push_str(&format!(` | Continues the surrounding multi-line statement/expression. |
| 385 | `                "{{\"id\":{},\"x\":{:.6},\"y\":{:.6},\"z\":{:.6},\"px\":{},\"py\":{}}}",` | Continues the surrounding multi-line statement/expression. |
| 386 | `                idx, lm.x, lm.y, lm.z, lm.px, lm.py` | Continues the surrounding multi-line statement/expression. |
| 387 | `            ));` | Continues the surrounding multi-line statement/expression. |
| 388 | `        } else {` | Continues the surrounding multi-line statement/expression. |
| 389 | `            out.push_str(&format!(` | Continues the surrounding multi-line statement/expression. |
| 390 | `                "{{\"id\":{},\"x\":null,\"y\":null,\"z\":null,\"px\":null,\"py\":null}}",` | Continues the surrounding multi-line statement/expression. |
| 391 | `                idx` | Continues the surrounding multi-line statement/expression. |
| 392 | `            ));` | Continues the surrounding multi-line statement/expression. |
| 393 | `        }` | Closes the current lexical block/scope. |
| 394 | `    }` | Closes the current lexical block/scope. |
| 395 | `` | Blank line used to visually separate logical units for readability. |
| 396 | `    out.push_str("]}");` | Continues the surrounding multi-line statement/expression. |
| 397 | `    out` | Continues the surrounding multi-line statement/expression. |
| 398 | `}` | Closes the current lexical block/scope. |
| 399 | `` | Blank line used to visually separate logical units for readability. |
| 400 | `fn parse_http_url(url: &str) -> Option<(String, u16, String)> {` | Parses only `http://host[:port]/path` URLs for lightweight posting support. |
| 401 | `    let rest = url.strip_prefix("http://")?;` | Introduces a local variable binding for this scope. |
| 402 | `    let (host_port, path) = match rest.split_once('/') {` | Introduces a local variable binding for this scope. |
| 403 | `        Some((hp, p)) => (hp, format!("/{}", p)),` | Continues the surrounding multi-line statement/expression. |
| 404 | `        None => (rest, "/".to_string()),` | Continues the surrounding multi-line statement/expression. |
| 405 | `    };` | Ends a block expression and yields its final value. |
| 406 | `    let (host, port) = match host_port.split_once(':') {` | Introduces a local variable binding for this scope. |
| 407 | `        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),` | Continues the surrounding multi-line statement/expression. |
| 408 | `        None => (host_port.to_string(), 80),` | Continues the surrounding multi-line statement/expression. |
| 409 | `    };` | Ends a block expression and yields its final value. |
| 410 | `    Some((host, port, path))` | Continues the surrounding multi-line statement/expression. |
| 411 | `}` | Closes the current lexical block/scope. |
| 412 | `` | Blank line used to visually separate logical units for readability. |
| 413 | `fn post_json_http(url: &str, body: &str, timeout_ms: u64) -> Result<()> {` | Sends one HTTP/1.1 POST request using raw `TcpStream` with configurable timeout. |
| 414 | `    let (host, port, path) = parse_http_url(url).with_context(\|\| {` | Introduces a local variable binding for this scope. |
| 415 | `        format!(` | Continues the surrounding multi-line statement/expression. |
| 416 | `            "Unsupported URL '{}'. Only plain http://host:port/path is supported",` | Continues the surrounding multi-line statement/expression. |
| 417 | `            url` | Continues the surrounding multi-line statement/expression. |
| 418 | `        )` | Continues the surrounding multi-line statement/expression. |
| 419 | `    })?;` | Propagates errors automatically with `?` if the called operation fails. |
| 420 | `` | Blank line used to visually separate logical units for readability. |
| 421 | `    let mut stream = TcpStream::connect((host.as_str(), port))` | Introduces a local variable binding for this scope. |
| 422 | `        .with_context(\|\| format!("Failed to connect to {}:{}", host, port))?;` | Propagates errors automatically with `?` if the called operation fails. |
| 423 | `    stream.set_write_timeout(Some(Duration::from_millis(timeout_ms)))?;` | Propagates errors automatically with `?` if the called operation fails. |
| 424 | `    stream.set_read_timeout(Some(Duration::from_millis(timeout_ms)))?;` | Propagates errors automatically with `?` if the called operation fails. |
| 425 | `` | Blank line used to visually separate logical units for readability. |
| 426 | `    let request = format!(` | Introduces a local variable binding for this scope. |
| 427 | `        "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",` | Continues the surrounding multi-line statement/expression. |
| 428 | `        path,` | Continues the surrounding multi-line statement/expression. |
| 429 | `        host,` | Continues the surrounding multi-line statement/expression. |
| 430 | `        body.len(),` | Continues the surrounding multi-line statement/expression. |
| 431 | `        body` | Continues the surrounding multi-line statement/expression. |
| 432 | `    );` | Continues the surrounding multi-line statement/expression. |
| 433 | `    stream.write_all(request.as_bytes())?;` | Propagates errors automatically with `?` if the called operation fails. |
| 434 | `` | Blank line used to visually separate logical units for readability. |
| 435 | `    let mut sink = [0_u8; 256];` | Introduces a local variable binding for this scope. |
| 436 | `    let _ = stream.read(&mut sink);` | Introduces a local variable binding for this scope. |
| 437 | `    Ok(())` | Continues the surrounding multi-line statement/expression. |
| 438 | `}` | Closes the current lexical block/scope. |
| 439 | `` | Blank line used to visually separate logical units for readability. |
| 440 | `fn emit_payload(cfg: &RunConfig, payload: &str) {` | Dispatches payload to stdout and optional server endpoint. |
| 441 | `    if cfg.show_stdout {` | Begins conditional branching based on runtime state. |
| 442 | `        println!("{payload}");` | Prints runtime output to stdout (for feature stream/log visibility). |
| 443 | `    }` | Closes the current lexical block/scope. |
| 444 | `    if let Some(url) = &cfg.server_url {` | Begins conditional branching based on runtime state. |
| 445 | `        if let Err(e) = post_json_http(url, payload, cfg.http_timeout_ms) {` | Begins conditional branching based on runtime state. |
| 446 | `            eprintln!("Feature POST failed: {e}");` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 447 | `        }` | Closes the current lexical block/scope. |
| 448 | `    }` | Closes the current lexical block/scope. |
| 449 | `}` | Closes the current lexical block/scope. |
| 450 | `` | Blank line used to visually separate logical units for readability. |
| 451 | `fn open_camera(camera_index: i32) -> Result<videoio::VideoCapture> {` | Opens camera with OS-specific backend preference and fallback strategy. |
| 452 | `    let backend = if cfg!(target_os = "macos") {` | Introduces a local variable binding for this scope. |
| 453 | `        videoio::CAP_AVFOUNDATION` | Continues the surrounding multi-line statement/expression. |
| 454 | `    } else {` | Continues the surrounding multi-line statement/expression. |
| 455 | `        videoio::CAP_ANY` | Continues the surrounding multi-line statement/expression. |
| 456 | `    };` | Ends a block expression and yields its final value. |
| 457 | `    let mut cam = videoio::VideoCapture::new(camera_index, backend)?;` | Introduces a local variable binding for this scope. |
| 458 | `    if !cam.is_opened()? {` | Begins conditional branching based on runtime state. |
| 459 | `        cam = videoio::VideoCapture::new(camera_index, videoio::CAP_ANY)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 460 | `    }` | Closes the current lexical block/scope. |
| 461 | `    if !cam.is_opened()? {` | Begins conditional branching based on runtime state. |
| 462 | `        bail!("Camera {} could not be opened", camera_index);` | Returns early with an error, usually after validation/runtime checks fail. |
| 463 | `    }` | Closes the current lexical block/scope. |
| 464 | `    Ok(cam)` | Continues the surrounding multi-line statement/expression. |
| 465 | `}` | Closes the current lexical block/scope. |
| 466 | `` | Blank line used to visually separate logical units for readability. |
| 467 | `fn draw_62_points(frame: &mut Mat, landmarks: &[Landmark]) -> Result<()> {` | Draws the selected feature points onto preview frame for visual debugging. |
| 468 | `    for idx in FEATURE_62_INDICES {` | Begins iteration over items/range to process repeated elements. |
| 469 | `        if let Some(lm) = landmarks.get(idx) {` | Begins conditional branching based on runtime state. |
| 470 | `            imgproc::circle(` | Continues the surrounding multi-line statement/expression. |
| 471 | `                frame,` | Continues the surrounding multi-line statement/expression. |
| 472 | `                Point::new(lm.px, lm.py),` | Continues the surrounding multi-line statement/expression. |
| 473 | `                2,` | Continues the surrounding multi-line statement/expression. |
| 474 | `                Scalar::new(0.0, 255.0, 255.0, 0.0),` | Continues the surrounding multi-line statement/expression. |
| 475 | `                -1,` | Continues the surrounding multi-line statement/expression. |
| 476 | `                imgproc::LINE_AA,` | Continues the surrounding multi-line statement/expression. |
| 477 | `                0,` | Continues the surrounding multi-line statement/expression. |
| 478 | `            )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 479 | `        }` | Closes the current lexical block/scope. |
| 480 | `    }` | Closes the current lexical block/scope. |
| 481 | `    Ok(())` | Continues the surrounding multi-line statement/expression. |
| 482 | `}` | Closes the current lexical block/scope. |
| 483 | `` | Blank line used to visually separate logical units for readability. |
| 484 | `fn load_symbol<T: Copy>(lib: &Library, name: &[u8]) -> Result<T> {` | Continues the surrounding multi-line statement/expression. |
| 485 | `    // SAFETY: symbol type and name are validated by local definitions aligned with MediaPipe C API.` | Comment documenting assumptions, especially around unsafe operations. |
| 486 | `    let sym = unsafe { lib.get::<T>(name)? };` | Introduces a local variable binding for this scope. |
| 487 | `    Ok(*sym)` | Continues the surrounding multi-line statement/expression. |
| 488 | `}` | Closes the current lexical block/scope. |
| 489 | `` | Blank line used to visually separate logical units for readability. |
| 490 | `impl MediaPipeApi {` | Starts methods responsible for library discovery and dynamic symbol binding. |
| 491 | `    fn load() -> Result<Self> {` | Discovers `libmediapipe.dylib`, loads it, and resolves required C API symbols. |
| 492 | `        let mut candidates = Vec::new();` | Introduces a local variable binding for this scope. |
| 493 | `        if let Ok(path) = env::var("MEDIAPIPE_LIB_PATH") {` | Begins conditional branching based on runtime state. |
| 494 | `            if !path.trim().is_empty() {` | Begins conditional branching based on runtime state. |
| 495 | `                push_unique_path(&mut candidates, PathBuf::from(path));` | Continues the surrounding multi-line statement/expression. |
| 496 | `            }` | Closes the current lexical block/scope. |
| 497 | `        }` | Closes the current lexical block/scope. |
| 498 | `` | Blank line used to visually separate logical units for readability. |
| 499 | `        // Prefer project-local virtualenv first, then pyenv installs.` | Comment documenting assumptions, especially around unsafe operations. |
| 500 | `        add_venv_mediapipe_candidates(Path::new(".venv"), &mut candidates);` | Continues the surrounding multi-line statement/expression. |
| 501 | `` | Blank line used to visually separate logical units for readability. |
| 502 | `        if let Ok(home) = env::var("HOME") {` | Begins conditional branching based on runtime state. |
| 503 | `            add_venv_mediapipe_candidates(` | Continues the surrounding multi-line statement/expression. |
| 504 | `                &Path::new(&home).join("Desktop/Rust-Eye-Tracking/eye_tracking/.venv"),` | Continues the surrounding multi-line statement/expression. |
| 505 | `                &mut candidates,` | Continues the surrounding multi-line statement/expression. |
| 506 | `            );` | Continues the surrounding multi-line statement/expression. |
| 507 | `` | Blank line used to visually separate logical units for readability. |
| 508 | `            let pyenv_versions = Path::new(&home).join(".pyenv/versions");` | Introduces a local variable binding for this scope. |
| 509 | `            if let Ok(entries) = fs::read_dir(&pyenv_versions) {` | Begins conditional branching based on runtime state. |
| 510 | `                for entry in entries.flatten() {` | Begins iteration over items/range to process repeated elements. |
| 511 | `                    let version_dir = entry.path();` | Introduces a local variable binding for this scope. |
| 512 | `                    if !version_dir.is_dir() {` | Begins conditional branching based on runtime state. |
| 513 | `                        continue;` | Continues the surrounding multi-line statement/expression. |
| 514 | `                    }` | Closes the current lexical block/scope. |
| 515 | `                    add_venv_mediapipe_candidates(&version_dir, &mut candidates);` | Continues the surrounding multi-line statement/expression. |
| 516 | `` | Blank line used to visually separate logical units for readability. |
| 517 | `                    let py_lib_root = version_dir.join("lib");` | Introduces a local variable binding for this scope. |
| 518 | `                    if let Ok(py_lib_entries) = fs::read_dir(py_lib_root) {` | Begins conditional branching based on runtime state. |
| 519 | `                        for py_lib_entry in py_lib_entries.flatten() {` | Begins iteration over items/range to process repeated elements. |
| 520 | `                            let py_lib_dir = py_lib_entry.path();` | Introduces a local variable binding for this scope. |
| 521 | `                            let Some(name) = py_lib_dir.file_name().and_then(\|x\| x.to_str()) else {` | Introduces a local variable binding for this scope. |
| 522 | `                                continue;` | Continues the surrounding multi-line statement/expression. |
| 523 | `                            };` | Ends a block expression and yields its final value. |
| 524 | `                            if !name.starts_with("python") {` | Begins conditional branching based on runtime state. |
| 525 | `                                continue;` | Continues the surrounding multi-line statement/expression. |
| 526 | `                            }` | Closes the current lexical block/scope. |
| 527 | `                            push_unique_path(` | Continues the surrounding multi-line statement/expression. |
| 528 | `                                &mut candidates,` | Continues the surrounding multi-line statement/expression. |
| 529 | `                                py_lib_dir` | Continues the surrounding multi-line statement/expression. |
| 530 | `                                    .join("site-packages/mediapipe/tasks/c/libmediapipe.dylib"),` | Continues the surrounding multi-line statement/expression. |
| 531 | `                            );` | Continues the surrounding multi-line statement/expression. |
| 532 | `                        }` | Closes the current lexical block/scope. |
| 533 | `                    }` | Closes the current lexical block/scope. |
| 534 | `                }` | Closes the current lexical block/scope. |
| 535 | `            }` | Closes the current lexical block/scope. |
| 536 | `        }` | Closes the current lexical block/scope. |
| 537 | `` | Blank line used to visually separate logical units for readability. |
| 538 | `        let lib_path = candidates.into_iter().find(\|p\| p.exists()).context(` | Introduces a local variable binding for this scope. |
| 539 | `            "Could not locate libmediapipe.dylib. Set MEDIAPIPE_LIB_PATH to the full library path.",` | Continues the surrounding multi-line statement/expression. |
| 540 | `        )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 541 | `        eprintln!("MediaPipe dylib: {}", lib_path.display());` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 542 | `` | Blank line used to visually separate logical units for readability. |
| 543 | `        // SAFETY: loading a dynamic library from an explicit user/system path.` | Comment documenting assumptions, especially around unsafe operations. |
| 544 | `        let lib = unsafe { Library::new(&lib_path) }` | Introduces a local variable binding for this scope. |
| 545 | `            .with_context(\|\| format!("Failed to load {}", lib_path.display()))?;` | Propagates errors automatically with `?` if the called operation fails. |
| 546 | `` | Blank line used to visually separate logical units for readability. |
| 547 | `        Ok(Self {` | Continues the surrounding multi-line statement/expression. |
| 548 | `            mp_error_free: load_symbol(&lib, b"MpErrorFree\0")?,` | Continues the surrounding multi-line statement/expression. |
| 549 | `            mp_image_create_from_uint8: load_symbol(&lib, b"MpImageCreateFromUint8Data\0")?,` | Continues the surrounding multi-line statement/expression. |
| 550 | `            mp_image_free: load_symbol(&lib, b"MpImageFree\0")?,` | Continues the surrounding multi-line statement/expression. |
| 551 | `            mp_face_landmarker_create: load_symbol(&lib, b"MpFaceLandmarkerCreate\0")?,` | Continues the surrounding multi-line statement/expression. |
| 552 | `            mp_face_landmarker_detect_image: load_symbol(&lib, b"MpFaceLandmarkerDetectImage\0")?,` | Continues the surrounding multi-line statement/expression. |
| 553 | `            mp_face_landmarker_close_result: load_symbol(&lib, b"MpFaceLandmarkerCloseResult\0")?,` | Continues the surrounding multi-line statement/expression. |
| 554 | `            mp_face_landmarker_close: load_symbol(&lib, b"MpFaceLandmarkerClose\0")?,` | Continues the surrounding multi-line statement/expression. |
| 555 | `            _lib: lib,` | Continues the surrounding multi-line statement/expression. |
| 556 | `        })` | Continues the surrounding multi-line statement/expression. |
| 557 | `    }` | Closes the current lexical block/scope. |
| 558 | `}` | Closes the current lexical block/scope. |
| 559 | `` | Blank line used to visually separate logical units for readability. |
| 560 | `fn mp_take_error(api: &MediaPipeApi, err: *mut c_char) -> String {` | Converts C error pointer to Rust string and frees C-allocated message. |
| 561 | `    if err.is_null() {` | Begins conditional branching based on runtime state. |
| 562 | `        return String::new();` | Returns from the current function immediately. |
| 563 | `    }` | Closes the current lexical block/scope. |
| 564 | `    // SAFETY: \`err\` is owned by MediaPipe and valid until MpErrorFree.` | Comment documenting assumptions, especially around unsafe operations. |
| 565 | `    let msg = unsafe { CStr::from_ptr(err) }` | Introduces a local variable binding for this scope. |
| 566 | `        .to_string_lossy()` | Continues the surrounding multi-line statement/expression. |
| 567 | `        .into_owned();` | Continues the surrounding multi-line statement/expression. |
| 568 | `    // SAFETY: freeing MediaPipe-allocated error message.` | Comment documenting assumptions, especially around unsafe operations. |
| 569 | `    unsafe { (api.mp_error_free)(err as *mut c_void) };` | Uses unsafe operation where caller must uphold FFI/memory validity guarantees. |
| 570 | `    msg` | Continues the surrounding multi-line statement/expression. |
| 571 | `}` | Closes the current lexical block/scope. |
| 572 | `` | Blank line used to visually separate logical units for readability. |
| 573 | `fn mp_status_to_result(` | Converts MediaPipe status + error pointer into idiomatic Rust `Result<()>`. |
| 574 | `    api: &MediaPipeApi,` | Continues the surrounding multi-line statement/expression. |
| 575 | `    status: i32,` | Continues the surrounding multi-line statement/expression. |
| 576 | `    err: *mut c_char,` | Continues the surrounding multi-line statement/expression. |
| 577 | `    context: &str,` | Continues the surrounding multi-line statement/expression. |
| 578 | `) -> Result<()> {` | Continues the surrounding multi-line statement/expression. |
| 579 | `    let err_text = mp_take_error(api, err);` | Introduces a local variable binding for this scope. |
| 580 | `` | Blank line used to visually separate logical units for readability. |
| 581 | `    if status == 0 {` | Begins conditional branching based on runtime state. |
| 582 | `        return Ok(());` | Returns from the current function immediately. |
| 583 | `    }` | Closes the current lexical block/scope. |
| 584 | `` | Blank line used to visually separate logical units for readability. |
| 585 | `    if err_text.is_empty() {` | Begins conditional branching based on runtime state. |
| 586 | `        bail!("{} failed with status {}", context, status);` | Returns early with an error, usually after validation/runtime checks fail. |
| 587 | `    }` | Closes the current lexical block/scope. |
| 588 | `    bail!("{} failed with status {}: {}", context, status, err_text);` | Returns early with an error, usually after validation/runtime checks fail. |
| 589 | `}` | Closes the current lexical block/scope. |
| 590 | `` | Blank line used to visually separate logical units for readability. |
| 591 | `impl MediaPipeLandmarker {` | Starts MediaPipe landmarker lifecycle methods: model resolution, creation, and detection. |
| 592 | `    fn resolve_model_path() -> Result<PathBuf> {` | Finds face-landmarker `.task` model using env override and known local candidates. |
| 593 | `        if let Ok(p) = env::var("EYE_TRACKING_FACE_LANDMARKER_MODEL") {` | Begins conditional branching based on runtime state. |
| 594 | `            let pb = PathBuf::from(p);` | Introduces a local variable binding for this scope. |
| 595 | `            if pb.exists() {` | Begins conditional branching based on runtime state. |
| 596 | `                return Ok(pb);` | Returns from the current function immediately. |
| 597 | `            }` | Closes the current lexical block/scope. |
| 598 | `        }` | Closes the current lexical block/scope. |
| 599 | `` | Blank line used to visually separate logical units for readability. |
| 600 | `        let mut candidates = vec![` | Introduces a local variable binding for this scope. |
| 601 | `            PathBuf::from("models/face_landmarker.task"),` | Continues the surrounding multi-line statement/expression. |
| 602 | `            PathBuf::from("face_landmarker.task"),` | Continues the surrounding multi-line statement/expression. |
| 603 | `            PathBuf::from("models/face_landmarker_v2_with_blendshapes.task"),` | Continues the surrounding multi-line statement/expression. |
| 604 | `            PathBuf::from("models/face_landmarker_v2.task"),` | Continues the surrounding multi-line statement/expression. |
| 605 | `            PathBuf::from("models/face_landmarker_with_blendshapes.task"),` | Continues the surrounding multi-line statement/expression. |
| 606 | `        ];` | Continues the surrounding multi-line statement/expression. |
| 607 | `        if let Ok(read_dir) = std::fs::read_dir("models") {` | Begins conditional branching based on runtime state. |
| 608 | `            for entry in read_dir.flatten() {` | Begins iteration over items/range to process repeated elements. |
| 609 | `                let path = entry.path();` | Introduces a local variable binding for this scope. |
| 610 | `                if let Some(name) = path.file_name().and_then(\|x\| x.to_str()) {` | Begins conditional branching based on runtime state. |
| 611 | `                    if name.starts_with("face_landmarker") && name.ends_with(".task") {` | Begins conditional branching based on runtime state. |
| 612 | `                        candidates.push(path);` | Continues the surrounding multi-line statement/expression. |
| 613 | `                    }` | Closes the current lexical block/scope. |
| 614 | `                }` | Closes the current lexical block/scope. |
| 615 | `            }` | Closes the current lexical block/scope. |
| 616 | `        }` | Closes the current lexical block/scope. |
| 617 | `` | Blank line used to visually separate logical units for readability. |
| 618 | `        candidates` | Continues the surrounding multi-line statement/expression. |
| 619 | `            .into_iter()` | Continues the surrounding multi-line statement/expression. |
| 620 | `            .find(\|p\| p.exists())` | Continues the surrounding multi-line statement/expression. |
| 621 | `            .context("No MediaPipe Face Landmarker .task model found")` | Attaches additional context to error chain for easier debugging. |
| 622 | `    }` | Closes the current lexical block/scope. |
| 623 | `` | Blank line used to visually separate logical units for readability. |
| 624 | `    fn new() -> Result<Self> {` | Creates MediaPipe landmarker, trying delegates in policy order and surfacing rich diagnostics. |
| 625 | `        let model_path = Self::resolve_model_path()?;` | Introduces a local variable binding for this scope. |
| 626 | `        let api = MediaPipeApi::load()?;` | Introduces a local variable binding for this scope. |
| 627 | `` | Blank line used to visually separate logical units for readability. |
| 628 | `        let model_cstr = CString::new(model_path.to_string_lossy().as_bytes())` | Introduces a local variable binding for this scope. |
| 629 | `            .context("Model path contains invalid interior null byte")?;` | Propagates errors automatically with `?` if the called operation fails. |
| 630 | `        eprintln!("MediaPipe task model: {}", model_path.display());` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 631 | `` | Blank line used to visually separate logical units for readability. |
| 632 | `        let delegates = mediapipe_delegate_candidates();` | Introduces a local variable binding for this scope. |
| 633 | `        let mut last_error = String::new();` | Introduces a local variable binding for this scope. |
| 634 | `` | Blank line used to visually separate logical units for readability. |
| 635 | `        for delegate in delegates {` | Begins iteration over items/range to process repeated elements. |
| 636 | `            let base_options = BaseOptionsC {` | Introduces a local variable binding for this scope. |
| 637 | `                model_asset_buffer: ptr::null(),` | Continues the surrounding multi-line statement/expression. |
| 638 | `                model_asset_buffer_count: 0,` | Continues the surrounding multi-line statement/expression. |
| 639 | `                model_asset_path: model_cstr.as_ptr(),` | Continues the surrounding multi-line statement/expression. |
| 640 | `                delegate,` | Continues the surrounding multi-line statement/expression. |
| 641 | `            };` | Ends a block expression and yields its final value. |
| 642 | `            let options = FaceLandmarkerOptionsC {` | Introduces a local variable binding for this scope. |
| 643 | `                base_options,` | Continues the surrounding multi-line statement/expression. |
| 644 | `                running_mode: MP_RUNNING_MODE_IMAGE,` | Continues the surrounding multi-line statement/expression. |
| 645 | `                num_faces: 1,` | Continues the surrounding multi-line statement/expression. |
| 646 | `                min_face_detection_confidence: 0.5,` | Continues the surrounding multi-line statement/expression. |
| 647 | `                min_face_presence_confidence: 0.5,` | Continues the surrounding multi-line statement/expression. |
| 648 | `                min_tracking_confidence: 0.5,` | Continues the surrounding multi-line statement/expression. |
| 649 | `                output_face_blendshapes: false,` | Continues the surrounding multi-line statement/expression. |
| 650 | `                output_facial_transformation_matrixes: false,` | Continues the surrounding multi-line statement/expression. |
| 651 | `                result_callback: None,` | Continues the surrounding multi-line statement/expression. |
| 652 | `            };` | Ends a block expression and yields its final value. |
| 653 | `` | Blank line used to visually separate logical units for readability. |
| 654 | `            let mut handle: *mut c_void = ptr::null_mut();` | Introduces a local variable binding for this scope. |
| 655 | `            let mut err: *mut c_char = ptr::null_mut();` | Introduces a local variable binding for this scope. |
| 656 | `            // SAFETY: calling C API with valid pointers and C-compatible structs.` | Comment documenting assumptions, especially around unsafe operations. |
| 657 | `            let status =` | Introduces a local variable binding for this scope. |
| 658 | `                unsafe { (api.mp_face_landmarker_create)(&options, &mut handle, &mut err) };` | Uses unsafe operation where caller must uphold FFI/memory validity guarantees. |
| 659 | `` | Blank line used to visually separate logical units for readability. |
| 660 | `            if status == 0 && !handle.is_null() {` | Begins conditional branching based on runtime state. |
| 661 | `                eprintln!("MediaPipe FaceLandmarker initialized with delegate={delegate}.");` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 662 | `                return Ok(Self { api, handle });` | Returns from the current function immediately. |
| 663 | `            }` | Closes the current lexical block/scope. |
| 664 | `` | Blank line used to visually separate logical units for readability. |
| 665 | `            let err_text = mp_take_error(&api, err);` | Introduces a local variable binding for this scope. |
| 666 | `            if err_text.is_empty() {` | Begins conditional branching based on runtime state. |
| 667 | `                last_error = format!("delegate={delegate}: status={status}");` | Continues the surrounding multi-line statement/expression. |
| 668 | `            } else {` | Continues the surrounding multi-line statement/expression. |
| 669 | `                last_error = format!("delegate={delegate}: {err_text}");` | Continues the surrounding multi-line statement/expression. |
| 670 | `            }` | Closes the current lexical block/scope. |
| 671 | `            eprintln!("MediaPipe init failed ({last_error})");` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 672 | `        }` | Closes the current lexical block/scope. |
| 673 | `` | Blank line used to visually separate logical units for readability. |
| 674 | `        if last_error.contains("kGpuService") \|\| last_error.contains("NSOpenGLPixelFormat") {` | Begins conditional branching based on runtime state. |
| 675 | `            bail!(` | Returns early with an error, usually after validation/runtime checks fail. |
| 676 | `                "MpFaceLandmarkerCreate failed due MediaPipe GPU service initialization on this macOS runtime ({last_error})"` | Continues the surrounding multi-line statement/expression. |
| 677 | `            );` | Continues the surrounding multi-line statement/expression. |
| 678 | `        }` | Closes the current lexical block/scope. |
| 679 | `        bail!("MpFaceLandmarkerCreate failed ({last_error})")` | Returns early with an error, usually after validation/runtime checks fail. |
| 680 | `    }` | Closes the current lexical block/scope. |
| 681 | `` | Blank line used to visually separate logical units for readability. |
| 682 | `    fn detect(&self, rgb_frame: &Mat) -> Result<Vec<Landmark>> {` | Runs one MediaPipe inference on an RGB frame and converts first-face results into `Landmark`. |
| 683 | `        let width = rgb_frame.cols();` | Introduces a local variable binding for this scope. |
| 684 | `        let height = rgb_frame.rows();` | Introduces a local variable binding for this scope. |
| 685 | `        let step = rgb_frame.step1(0)? as i32;` | Introduces a local variable binding for this scope. |
| 686 | `        let bytes = rgb_frame.data_bytes()?;` | Introduces a local variable binding for this scope. |
| 687 | `` | Blank line used to visually separate logical units for readability. |
| 688 | `        let mut image_ptr: *mut c_void = ptr::null_mut();` | Introduces a local variable binding for this scope. |
| 689 | `        let mut err: *mut c_char = ptr::null_mut();` | Introduces a local variable binding for this scope. |
| 690 | `        // SAFETY: passing valid image buffer pointers from OpenCV Mat.` | Comment documenting assumptions, especially around unsafe operations. |
| 691 | `        let status = unsafe {` | Introduces a local variable binding for this scope. |
| 692 | `            (self.api.mp_image_create_from_uint8)(` | Continues the surrounding multi-line statement/expression. |
| 693 | `                MP_IMAGE_FORMAT_SRGB,` | Continues the surrounding multi-line statement/expression. |
| 694 | `                width,` | Continues the surrounding multi-line statement/expression. |
| 695 | `                height,` | Continues the surrounding multi-line statement/expression. |
| 696 | `                bytes.as_ptr(),` | Continues the surrounding multi-line statement/expression. |
| 697 | `                step,` | Continues the surrounding multi-line statement/expression. |
| 698 | `                &mut image_ptr,` | Continues the surrounding multi-line statement/expression. |
| 699 | `                &mut err,` | Continues the surrounding multi-line statement/expression. |
| 700 | `            )` | Continues the surrounding multi-line statement/expression. |
| 701 | `        };` | Ends a block expression and yields its final value. |
| 702 | `        mp_status_to_result(&self.api, status, err, "MpImageCreateFromUint8Data")?;` | Propagates errors automatically with `?` if the called operation fails. |
| 703 | `        if image_ptr.is_null() {` | Begins conditional branching based on runtime state. |
| 704 | `            bail!("MpImageCreateFromUint8Data returned null image");` | Returns early with an error, usually after validation/runtime checks fail. |
| 705 | `        }` | Closes the current lexical block/scope. |
| 706 | `` | Blank line used to visually separate logical units for readability. |
| 707 | `        let mut result = FaceLandmarkerResultC {` | Introduces a local variable binding for this scope. |
| 708 | `            face_landmarks: ptr::null(),` | Continues the surrounding multi-line statement/expression. |
| 709 | `            face_landmarks_count: 0,` | Continues the surrounding multi-line statement/expression. |
| 710 | `            face_blendshapes: ptr::null(),` | Continues the surrounding multi-line statement/expression. |
| 711 | `            face_blendshapes_count: 0,` | Continues the surrounding multi-line statement/expression. |
| 712 | `            facial_transformation_matrixes: ptr::null(),` | Continues the surrounding multi-line statement/expression. |
| 713 | `            facial_transformation_matrixes_count: 0,` | Continues the surrounding multi-line statement/expression. |
| 714 | `        };` | Ends a block expression and yields its final value. |
| 715 | `        let mut err_detect: *mut c_char = ptr::null_mut();` | Introduces a local variable binding for this scope. |
| 716 | `        // SAFETY: calling detect with valid landmarker handle and image pointer.` | Comment documenting assumptions, especially around unsafe operations. |
| 717 | `        let detect_status = unsafe {` | Introduces a local variable binding for this scope. |
| 718 | `            (self.api.mp_face_landmarker_detect_image)(` | Continues the surrounding multi-line statement/expression. |
| 719 | `                self.handle,` | Continues the surrounding multi-line statement/expression. |
| 720 | `                image_ptr,` | Continues the surrounding multi-line statement/expression. |
| 721 | `                ptr::null(),` | Continues the surrounding multi-line statement/expression. |
| 722 | `                &mut result,` | Continues the surrounding multi-line statement/expression. |
| 723 | `                &mut err_detect,` | Continues the surrounding multi-line statement/expression. |
| 724 | `            )` | Continues the surrounding multi-line statement/expression. |
| 725 | `        };` | Ends a block expression and yields its final value. |
| 726 | `` | Blank line used to visually separate logical units for readability. |
| 727 | `        let detect_res = mp_status_to_result(` | Introduces a local variable binding for this scope. |
| 728 | `            &self.api,` | Continues the surrounding multi-line statement/expression. |
| 729 | `            detect_status,` | Continues the surrounding multi-line statement/expression. |
| 730 | `            err_detect,` | Continues the surrounding multi-line statement/expression. |
| 731 | `            "MpFaceLandmarkerDetectImage",` | Continues the surrounding multi-line statement/expression. |
| 732 | `        );` | Continues the surrounding multi-line statement/expression. |
| 733 | `        if let Err(e) = detect_res {` | Begins conditional branching based on runtime state. |
| 734 | `            // SAFETY: free image allocated by MediaPipe.` | Comment documenting assumptions, especially around unsafe operations. |
| 735 | `            unsafe { (self.api.mp_image_free)(image_ptr) };` | Uses unsafe operation where caller must uphold FFI/memory validity guarantees. |
| 736 | `            return Err(e);` | Returns from the current function immediately. |
| 737 | `        }` | Closes the current lexical block/scope. |
| 738 | `` | Blank line used to visually separate logical units for readability. |
| 739 | `        let mut landmarks = Vec::new();` | Introduces a local variable binding for this scope. |
| 740 | `        if !result.face_landmarks.is_null() && result.face_landmarks_count > 0 {` | Begins conditional branching based on runtime state. |
| 741 | `            // SAFETY: pointers are valid until MpFaceLandmarkerCloseResult is called.` | Comment documenting assumptions, especially around unsafe operations. |
| 742 | `            let faces = unsafe {` | Introduces a local variable binding for this scope. |
| 743 | `                std::slice::from_raw_parts(` | Continues the surrounding multi-line statement/expression. |
| 744 | `                    result.face_landmarks,` | Continues the surrounding multi-line statement/expression. |
| 745 | `                    result.face_landmarks_count as usize,` | Continues the surrounding multi-line statement/expression. |
| 746 | `                )` | Continues the surrounding multi-line statement/expression. |
| 747 | `            };` | Ends a block expression and yields its final value. |
| 748 | `            let first_face = &faces[0];` | Introduces a local variable binding for this scope. |
| 749 | `            if !first_face.landmarks.is_null() && first_face.landmarks_count > 0 {` | Begins conditional branching based on runtime state. |
| 750 | `                // SAFETY: pointers are valid per result struct contract.` | Comment documenting assumptions, especially around unsafe operations. |
| 751 | `                let raw = unsafe {` | Introduces a local variable binding for this scope. |
| 752 | `                    std::slice::from_raw_parts(` | Continues the surrounding multi-line statement/expression. |
| 753 | `                        first_face.landmarks,` | Continues the surrounding multi-line statement/expression. |
| 754 | `                        first_face.landmarks_count as usize,` | Continues the surrounding multi-line statement/expression. |
| 755 | `                    )` | Continues the surrounding multi-line statement/expression. |
| 756 | `                };` | Ends a block expression and yields its final value. |
| 757 | `                landmarks.reserve(raw.len());` | Continues the surrounding multi-line statement/expression. |
| 758 | `                for lm in raw {` | Begins iteration over items/range to process repeated elements. |
| 759 | `                    let px = (lm.x * width as f32).round() as i32;` | Introduces a local variable binding for this scope. |
| 760 | `                    let py = (lm.y * height as f32).round() as i32;` | Introduces a local variable binding for this scope. |
| 761 | `                    landmarks.push(Landmark {` | Continues the surrounding multi-line statement/expression. |
| 762 | `                        x: lm.x,` | Continues the surrounding multi-line statement/expression. |
| 763 | `                        y: lm.y,` | Continues the surrounding multi-line statement/expression. |
| 764 | `                        z: lm.z,` | Continues the surrounding multi-line statement/expression. |
| 765 | `                        px: px.clamp(0, width.saturating_sub(1)),` | Continues the surrounding multi-line statement/expression. |
| 766 | `                        py: py.clamp(0, height.saturating_sub(1)),` | Continues the surrounding multi-line statement/expression. |
| 767 | `                    });` | Continues the surrounding multi-line statement/expression. |
| 768 | `                }` | Closes the current lexical block/scope. |
| 769 | `            }` | Closes the current lexical block/scope. |
| 770 | `        }` | Closes the current lexical block/scope. |
| 771 | `` | Blank line used to visually separate logical units for readability. |
| 772 | `        // SAFETY: free result/image allocated by MediaPipe C API.` | Comment documenting assumptions, especially around unsafe operations. |
| 773 | `        unsafe {` | Uses unsafe operation where caller must uphold FFI/memory validity guarantees. |
| 774 | `            (self.api.mp_face_landmarker_close_result)(&mut result);` | Continues the surrounding multi-line statement/expression. |
| 775 | `            (self.api.mp_image_free)(image_ptr);` | Continues the surrounding multi-line statement/expression. |
| 776 | `        }` | Closes the current lexical block/scope. |
| 777 | `        Ok(landmarks)` | Continues the surrounding multi-line statement/expression. |
| 778 | `    }` | Closes the current lexical block/scope. |
| 779 | `}` | Closes the current lexical block/scope. |
| 780 | `` | Blank line used to visually separate logical units for readability. |
| 781 | `impl Drop for MediaPipeLandmarker {` | Registers deterministic native resource cleanup when Rust object goes out of scope. |
| 782 | `    fn drop(&mut self) {` | Closes landmarker handle and logs warnings if native close reports an error. |
| 783 | `        if self.handle.is_null() {` | Begins conditional branching based on runtime state. |
| 784 | `            return;` | Continues the surrounding multi-line statement/expression. |
| 785 | `        }` | Closes the current lexical block/scope. |
| 786 | `        let mut err: *mut c_char = ptr::null_mut();` | Introduces a local variable binding for this scope. |
| 787 | `        // SAFETY: closing valid MediaPipe landmarker handle during drop.` | Comment documenting assumptions, especially around unsafe operations. |
| 788 | `        let status = unsafe { (self.api.mp_face_landmarker_close)(self.handle, &mut err) };` | Introduces a local variable binding for this scope. |
| 789 | `        if status != 0 {` | Begins conditional branching based on runtime state. |
| 790 | `            let msg = if err.is_null() {` | Introduces a local variable binding for this scope. |
| 791 | `                format!("status {}", status)` | Continues the surrounding multi-line statement/expression. |
| 792 | `            } else {` | Continues the surrounding multi-line statement/expression. |
| 793 | `                // SAFETY: err pointer is valid until freed.` | Comment documenting assumptions, especially around unsafe operations. |
| 794 | `                let text = unsafe { CStr::from_ptr(err) }` | Introduces a local variable binding for this scope. |
| 795 | `                    .to_string_lossy()` | Continues the surrounding multi-line statement/expression. |
| 796 | `                    .into_owned();` | Continues the surrounding multi-line statement/expression. |
| 797 | `                // SAFETY: freeing error string from MediaPipe allocator.` | Comment documenting assumptions, especially around unsafe operations. |
| 798 | `                unsafe { (self.api.mp_error_free)(err as *mut c_void) };` | Uses unsafe operation where caller must uphold FFI/memory validity guarantees. |
| 799 | `                text` | Continues the surrounding multi-line statement/expression. |
| 800 | `            };` | Ends a block expression and yields its final value. |
| 801 | `            eprintln!("MediaPipe close warning: {msg}");` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 802 | `        }` | Closes the current lexical block/scope. |
| 803 | `        self.handle = ptr::null_mut();` | Continues the surrounding multi-line statement/expression. |
| 804 | `    }` | Closes the current lexical block/scope. |
| 805 | `}` | Closes the current lexical block/scope. |
| 806 | `` | Blank line used to visually separate logical units for readability. |
| 807 | `fn run_mediapipe_backend(cfg: &RunConfig) -> Result<()> {` | Executes realtime loop using MediaPipe backend from camera capture to payload emission. |
| 808 | `    let landmarker = MediaPipeLandmarker::new()?;` | Introduces a local variable binding for this scope. |
| 809 | `    let mut cam = open_camera(cfg.camera_index)?;` | Introduces a local variable binding for this scope. |
| 810 | `` | Blank line used to visually separate logical units for readability. |
| 811 | `    highgui::named_window("Eye Tracking (Rust + MediaPipe)", highgui::WINDOW_AUTOSIZE)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 812 | `` | Blank line used to visually separate logical units for readability. |
| 813 | `    let mut frame = Mat::default();` | Introduces a local variable binding for this scope. |
| 814 | `    let mut rgb = Mat::default();` | Introduces a local variable binding for this scope. |
| 815 | `    let mut frame_id: u64 = 0;` | Introduces a local variable binding for this scope. |
| 816 | `` | Blank line used to visually separate logical units for readability. |
| 817 | `    loop {` | Continues the surrounding multi-line statement/expression. |
| 818 | `        cam.read(&mut frame)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 819 | `        if frame.empty() {` | Begins conditional branching based on runtime state. |
| 820 | `            continue;` | Continues the surrounding multi-line statement/expression. |
| 821 | `        }` | Closes the current lexical block/scope. |
| 822 | `        frame_id = frame_id.saturating_add(1);` | Continues the surrounding multi-line statement/expression. |
| 823 | `` | Blank line used to visually separate logical units for readability. |
| 824 | `        imgproc::cvt_color(` | Continues the surrounding multi-line statement/expression. |
| 825 | `            &frame,` | Continues the surrounding multi-line statement/expression. |
| 826 | `            &mut rgb,` | Continues the surrounding multi-line statement/expression. |
| 827 | `            imgproc::COLOR_BGR2RGB,` | Continues the surrounding multi-line statement/expression. |
| 828 | `            0,` | Continues the surrounding multi-line statement/expression. |
| 829 | `            core::AlgorithmHint::ALGO_HINT_DEFAULT,` | Continues the surrounding multi-line statement/expression. |
| 830 | `        )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 831 | `` | Blank line used to visually separate logical units for readability. |
| 832 | `        let landmarks = landmarker.detect(&rgb)?;` | Introduces a local variable binding for this scope. |
| 833 | `        let detected = !landmarks.is_empty();` | Introduces a local variable binding for this scope. |
| 834 | `` | Blank line used to visually separate logical units for readability. |
| 835 | `        if detected {` | Begins conditional branching based on runtime state. |
| 836 | `            draw_62_points(&mut frame, &landmarks)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 837 | `            imgproc::put_text(` | Continues the surrounding multi-line statement/expression. |
| 838 | `                &mut frame,` | Continues the surrounding multi-line statement/expression. |
| 839 | `                &format!(` | Continues the surrounding multi-line statement/expression. |
| 840 | `                    "MediaPipe: {} landmarks (showing {})",` | Continues the surrounding multi-line statement/expression. |
| 841 | `                    landmarks.len(),` | Continues the surrounding multi-line statement/expression. |
| 842 | `                    FEATURE_62_INDICES.len()` | Continues the surrounding multi-line statement/expression. |
| 843 | `                ),` | Continues the surrounding multi-line statement/expression. |
| 844 | `                Point::new(10, 24),` | Continues the surrounding multi-line statement/expression. |
| 845 | `                imgproc::FONT_HERSHEY_SIMPLEX,` | Continues the surrounding multi-line statement/expression. |
| 846 | `                0.6,` | Continues the surrounding multi-line statement/expression. |
| 847 | `                Scalar::new(255.0, 255.0, 0.0, 0.0),` | Continues the surrounding multi-line statement/expression. |
| 848 | `                2,` | Continues the surrounding multi-line statement/expression. |
| 849 | `                imgproc::LINE_AA,` | Continues the surrounding multi-line statement/expression. |
| 850 | `                false,` | Continues the surrounding multi-line statement/expression. |
| 851 | `            )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 852 | `        } else {` | Continues the surrounding multi-line statement/expression. |
| 853 | `            imgproc::put_text(` | Continues the surrounding multi-line statement/expression. |
| 854 | `                &mut frame,` | Continues the surrounding multi-line statement/expression. |
| 855 | `                "No face detected",` | Continues the surrounding multi-line statement/expression. |
| 856 | `                Point::new(10, 24),` | Continues the surrounding multi-line statement/expression. |
| 857 | `                imgproc::FONT_HERSHEY_SIMPLEX,` | Continues the surrounding multi-line statement/expression. |
| 858 | `                0.6,` | Continues the surrounding multi-line statement/expression. |
| 859 | `                Scalar::new(0.0, 0.0, 255.0, 0.0),` | Continues the surrounding multi-line statement/expression. |
| 860 | `                2,` | Continues the surrounding multi-line statement/expression. |
| 861 | `                imgproc::LINE_AA,` | Continues the surrounding multi-line statement/expression. |
| 862 | `                false,` | Continues the surrounding multi-line statement/expression. |
| 863 | `            )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 864 | `        }` | Closes the current lexical block/scope. |
| 865 | `` | Blank line used to visually separate logical units for readability. |
| 866 | `        if (frame_id as usize).is_multiple_of(cfg.send_every_n) {` | Begins conditional branching based on runtime state. |
| 867 | `            let payload =` | Introduces a local variable binding for this scope. |
| 868 | `                build_payload_json(frame_id, detected, frame.cols(), frame.rows(), &landmarks);` | Continues the surrounding multi-line statement/expression. |
| 869 | `            emit_payload(cfg, &payload);` | Continues the surrounding multi-line statement/expression. |
| 870 | `        }` | Closes the current lexical block/scope. |
| 871 | `` | Blank line used to visually separate logical units for readability. |
| 872 | `        highgui::imshow("Eye Tracking (Rust + MediaPipe)", &frame)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 873 | `        let key = highgui::wait_key(1)?;` | Introduces a local variable binding for this scope. |
| 874 | `        if key == 27 {` | Begins conditional branching based on runtime state. |
| 875 | `            break;` | Continues the surrounding multi-line statement/expression. |
| 876 | `        }` | Closes the current lexical block/scope. |
| 877 | `    }` | Closes the current lexical block/scope. |
| 878 | `` | Blank line used to visually separate logical units for readability. |
| 879 | `    Ok(())` | Continues the surrounding multi-line statement/expression. |
| 880 | `}` | Closes the current lexical block/scope. |
| 881 | `` | Blank line used to visually separate logical units for readability. |
| 882 | `fn run_opencv_backend(cfg: &RunConfig) -> Result<()> {` | Executes fallback realtime loop using Haar face detection + OpenCV DNN landmark model. |
| 883 | `    let cascade_path = first_existing(&[` | Introduces a local variable binding for this scope. |
| 884 | `        "haarcascade_frontalface_default.xml",` | Continues the surrounding multi-line statement/expression. |
| 885 | `        "models/haarcascade_frontalface_default.xml",` | Continues the surrounding multi-line statement/expression. |
| 886 | `    ])` | Continues the surrounding multi-line statement/expression. |
| 887 | `    .context("Missing haarcascade_frontalface_default.xml")?;` | Propagates errors automatically with `?` if the called operation fails. |
| 888 | `    let model_path = first_existing(&["models/face_landmark.tflite", "face_landmark.tflite"])` | Introduces a local variable binding for this scope. |
| 889 | `        .context("Missing face_landmark.tflite model")?;` | Propagates errors automatically with `?` if the called operation fails. |
| 890 | `` | Blank line used to visually separate logical units for readability. |
| 891 | `    let mut face_cascade = objdetect::CascadeClassifier::new(` | Introduces a local variable binding for this scope. |
| 892 | `        cascade_path` | Continues the surrounding multi-line statement/expression. |
| 893 | `            .to_str()` | Continues the surrounding multi-line statement/expression. |
| 894 | `            .context("Cascade path is not valid UTF-8")?,` | Attaches additional context to error chain for easier debugging. |
| 895 | `    )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 896 | `    let mut net = dnn::read_net_from_tf_lite(` | Introduces a local variable binding for this scope. |
| 897 | `        model_path` | Continues the surrounding multi-line statement/expression. |
| 898 | `            .to_str()` | Continues the surrounding multi-line statement/expression. |
| 899 | `            .context("Model path is not valid UTF-8")?,` | Attaches additional context to error chain for easier debugging. |
| 900 | `    )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 901 | `    net.set_preferable_backend(dnn::DNN_BACKEND_OPENCV)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 902 | `    net.set_preferable_target(dnn::DNN_TARGET_CPU)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 903 | `` | Blank line used to visually separate logical units for readability. |
| 904 | `    let mut cam = open_camera(cfg.camera_index)?;` | Introduces a local variable binding for this scope. |
| 905 | `    highgui::named_window("Eye Tracking (Rust + OpenCV)", highgui::WINDOW_AUTOSIZE)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 906 | `` | Blank line used to visually separate logical units for readability. |
| 907 | `    let mut frame = Mat::default();` | Introduces a local variable binding for this scope. |
| 908 | `    let mut gray = Mat::default();` | Introduces a local variable binding for this scope. |
| 909 | `    let mut frame_id: u64 = 0;` | Introduces a local variable binding for this scope. |
| 910 | `` | Blank line used to visually separate logical units for readability. |
| 911 | `    loop {` | Continues the surrounding multi-line statement/expression. |
| 912 | `        cam.read(&mut frame)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 913 | `        if frame.empty() {` | Begins conditional branching based on runtime state. |
| 914 | `            continue;` | Continues the surrounding multi-line statement/expression. |
| 915 | `        }` | Closes the current lexical block/scope. |
| 916 | `        frame_id = frame_id.saturating_add(1);` | Continues the surrounding multi-line statement/expression. |
| 917 | `` | Blank line used to visually separate logical units for readability. |
| 918 | `        let frame_w = frame.cols();` | Introduces a local variable binding for this scope. |
| 919 | `        let frame_h = frame.rows();` | Introduces a local variable binding for this scope. |
| 920 | `` | Blank line used to visually separate logical units for readability. |
| 921 | `        imgproc::cvt_color(` | Continues the surrounding multi-line statement/expression. |
| 922 | `            &frame,` | Continues the surrounding multi-line statement/expression. |
| 923 | `            &mut gray,` | Continues the surrounding multi-line statement/expression. |
| 924 | `            imgproc::COLOR_BGR2GRAY,` | Continues the surrounding multi-line statement/expression. |
| 925 | `            0,` | Continues the surrounding multi-line statement/expression. |
| 926 | `            core::AlgorithmHint::ALGO_HINT_DEFAULT,` | Continues the surrounding multi-line statement/expression. |
| 927 | `        )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 928 | `        let mut faces = Vector::<Rect>::new();` | Introduces a local variable binding for this scope. |
| 929 | `        face_cascade.detect_multi_scale(` | Continues the surrounding multi-line statement/expression. |
| 930 | `            &gray,` | Continues the surrounding multi-line statement/expression. |
| 931 | `            &mut faces,` | Continues the surrounding multi-line statement/expression. |
| 932 | `            1.1,` | Continues the surrounding multi-line statement/expression. |
| 933 | `            3,` | Continues the surrounding multi-line statement/expression. |
| 934 | `            objdetect::CASCADE_SCALE_IMAGE,` | Continues the surrounding multi-line statement/expression. |
| 935 | `            Size::new(80, 80),` | Continues the surrounding multi-line statement/expression. |
| 936 | `            Size::new(0, 0),` | Continues the surrounding multi-line statement/expression. |
| 937 | `        )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 938 | `` | Blank line used to visually separate logical units for readability. |
| 939 | `        let mut landmarks: Vec<Landmark> = Vec::new();` | Introduces a local variable binding for this scope. |
| 940 | `` | Blank line used to visually separate logical units for readability. |
| 941 | `        if let Some(face) = largest_rect(&faces) {` | Begins conditional branching based on runtime state. |
| 942 | `            let roi = expanded_square_rect(face, frame_w, frame_h, 1.55);` | Introduces a local variable binding for this scope. |
| 943 | `            let crop = Mat::roi(&frame, roi)?;` | Introduces a local variable binding for this scope. |
| 944 | `            let blob = dnn::blob_from_image(` | Introduces a local variable binding for this scope. |
| 945 | `                &crop,` | Continues the surrounding multi-line statement/expression. |
| 946 | `                1.0 / 255.0,` | Continues the surrounding multi-line statement/expression. |
| 947 | `                Size::new(192, 192),` | Continues the surrounding multi-line statement/expression. |
| 948 | `                Scalar::default(),` | Continues the surrounding multi-line statement/expression. |
| 949 | `                true,` | Continues the surrounding multi-line statement/expression. |
| 950 | `                false,` | Continues the surrounding multi-line statement/expression. |
| 951 | `                core::CV_32F,` | Continues the surrounding multi-line statement/expression. |
| 952 | `            )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 953 | `            net.set_input(&blob, "", 1.0, Scalar::default())?;` | Propagates errors automatically with `?` if the called operation fails. |
| 954 | `            let out_names = net.get_unconnected_out_layers_names()?;` | Introduces a local variable binding for this scope. |
| 955 | `            let mut outs = Vector::<Mat>::new();` | Introduces a local variable binding for this scope. |
| 956 | `            net.forward(&mut outs, &out_names)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 957 | `` | Blank line used to visually separate logical units for readability. |
| 958 | `            landmarks = decode_468_landmarks(&outs, roi, frame_w, frame_h)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 959 | `` | Blank line used to visually separate logical units for readability. |
| 960 | `            imgproc::rectangle(` | Continues the surrounding multi-line statement/expression. |
| 961 | `                &mut frame,` | Continues the surrounding multi-line statement/expression. |
| 962 | `                roi,` | Continues the surrounding multi-line statement/expression. |
| 963 | `                Scalar::new(0.0, 255.0, 0.0, 0.0),` | Continues the surrounding multi-line statement/expression. |
| 964 | `                2,` | Continues the surrounding multi-line statement/expression. |
| 965 | `                imgproc::LINE_8,` | Continues the surrounding multi-line statement/expression. |
| 966 | `                0,` | Continues the surrounding multi-line statement/expression. |
| 967 | `            )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 968 | `            draw_62_points(&mut frame, &landmarks)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 969 | `` | Blank line used to visually separate logical units for readability. |
| 970 | `            imgproc::put_text(` | Continues the surrounding multi-line statement/expression. |
| 971 | `                &mut frame,` | Continues the surrounding multi-line statement/expression. |
| 972 | `                "OpenCV DNN: Landmarks 468 (showing 62)",` | Continues the surrounding multi-line statement/expression. |
| 973 | `                Point::new(10, 24),` | Continues the surrounding multi-line statement/expression. |
| 974 | `                imgproc::FONT_HERSHEY_SIMPLEX,` | Continues the surrounding multi-line statement/expression. |
| 975 | `                0.6,` | Continues the surrounding multi-line statement/expression. |
| 976 | `                Scalar::new(255.0, 255.0, 0.0, 0.0),` | Continues the surrounding multi-line statement/expression. |
| 977 | `                2,` | Continues the surrounding multi-line statement/expression. |
| 978 | `                imgproc::LINE_AA,` | Continues the surrounding multi-line statement/expression. |
| 979 | `                false,` | Continues the surrounding multi-line statement/expression. |
| 980 | `            )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 981 | `        } else {` | Continues the surrounding multi-line statement/expression. |
| 982 | `            imgproc::put_text(` | Continues the surrounding multi-line statement/expression. |
| 983 | `                &mut frame,` | Continues the surrounding multi-line statement/expression. |
| 984 | `                "No face detected",` | Continues the surrounding multi-line statement/expression. |
| 985 | `                Point::new(10, 24),` | Continues the surrounding multi-line statement/expression. |
| 986 | `                imgproc::FONT_HERSHEY_SIMPLEX,` | Continues the surrounding multi-line statement/expression. |
| 987 | `                0.6,` | Continues the surrounding multi-line statement/expression. |
| 988 | `                Scalar::new(0.0, 0.0, 255.0, 0.0),` | Continues the surrounding multi-line statement/expression. |
| 989 | `                2,` | Continues the surrounding multi-line statement/expression. |
| 990 | `                imgproc::LINE_AA,` | Continues the surrounding multi-line statement/expression. |
| 991 | `                false,` | Continues the surrounding multi-line statement/expression. |
| 992 | `            )?;` | Propagates errors automatically with `?` if the called operation fails. |
| 993 | `        }` | Closes the current lexical block/scope. |
| 994 | `` | Blank line used to visually separate logical units for readability. |
| 995 | `        if (frame_id as usize).is_multiple_of(cfg.send_every_n) {` | Begins conditional branching based on runtime state. |
| 996 | `            let detected = !landmarks.is_empty();` | Introduces a local variable binding for this scope. |
| 997 | `            let payload = build_payload_json(frame_id, detected, frame_w, frame_h, &landmarks);` | Introduces a local variable binding for this scope. |
| 998 | `            emit_payload(cfg, &payload);` | Continues the surrounding multi-line statement/expression. |
| 999 | `        }` | Closes the current lexical block/scope. |
| 1000 | `` | Blank line used to visually separate logical units for readability. |
| 1001 | `        highgui::imshow("Eye Tracking (Rust + OpenCV)", &frame)?;` | Propagates errors automatically with `?` if the called operation fails. |
| 1002 | `        let key = highgui::wait_key(1)?;` | Introduces a local variable binding for this scope. |
| 1003 | `        if key == 27 {` | Begins conditional branching based on runtime state. |
| 1004 | `            break;` | Continues the surrounding multi-line statement/expression. |
| 1005 | `        }` | Closes the current lexical block/scope. |
| 1006 | `    }` | Closes the current lexical block/scope. |
| 1007 | `` | Blank line used to visually separate logical units for readability. |
| 1008 | `    Ok(())` | Continues the surrounding multi-line statement/expression. |
| 1009 | `}` | Closes the current lexical block/scope. |
| 1010 | `` | Blank line used to visually separate logical units for readability. |
| 1011 | `fn main() -> Result<()> {` | Program entry point: loads config, applies backend policy, and handles fallback behavior. |
| 1012 | `    let cfg = RunConfig {` | Introduces a local variable binding for this scope. |
| 1013 | `        show_stdout: env_bool("EYE_TRACKING_FEATURES_STDOUT", true),` | Continues the surrounding multi-line statement/expression. |
| 1014 | `        server_url: env::var("EYE_TRACKING_FEATURES_SERVER_URL").ok(),` | Continues the surrounding multi-line statement/expression. |
| 1015 | `        send_every_n: env_usize("EYE_TRACKING_FEATURES_SEND_EVERY_N", 1),` | Continues the surrounding multi-line statement/expression. |
| 1016 | `        http_timeout_ms: env_u64("EYE_TRACKING_FEATURES_HTTP_TIMEOUT_MS", 250),` | Continues the surrounding multi-line statement/expression. |
| 1017 | `        camera_index: env_i32("EYE_TRACKING_CAMERA_INDEX", 0),` | Continues the surrounding multi-line statement/expression. |
| 1018 | `    };` | Ends a block expression and yields its final value. |
| 1019 | `` | Blank line used to visually separate logical units for readability. |
| 1020 | `    let backend = env::var("EYE_TRACKING_BACKEND").unwrap_or_else(\|_\| "mediapipe".to_string());` | Introduces a local variable binding for this scope. |
| 1021 | `    let strict = backend.eq_ignore_ascii_case("mediapipe_strict");` | Introduces a local variable binding for this scope. |
| 1022 | `` | Blank line used to visually separate logical units for readability. |
| 1023 | `    if backend.eq_ignore_ascii_case("opencv") {` | Begins conditional branching based on runtime state. |
| 1024 | `        return run_opencv_backend(&cfg);` | Returns from the current function immediately. |
| 1025 | `    }` | Closes the current lexical block/scope. |
| 1026 | `` | Blank line used to visually separate logical units for readability. |
| 1027 | `    match run_mediapipe_backend(&cfg) {` | Starts pattern matching to handle multiple result shapes explicitly. |
| 1028 | `        Ok(()) => Ok(()),` | Continues the surrounding multi-line statement/expression. |
| 1029 | `        Err(e) => {` | Continues the surrounding multi-line statement/expression. |
| 1030 | `            if strict {` | Begins conditional branching based on runtime state. |
| 1031 | `                return Err(e).context("MediaPipe strict mode is enabled");` | Attaches additional context to error chain for easier debugging. |
| 1032 | `            }` | Closes the current lexical block/scope. |
| 1033 | `            eprintln!("MediaPipe backend failed: {e}");` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 1034 | `            eprintln!("Falling back to OpenCV DNN backend.");` | Prints diagnostic information to stderr (warnings/fallback reasons). |
| 1035 | `            run_opencv_backend(&cfg)` | Continues the surrounding multi-line statement/expression. |
| 1036 | `        }` | Closes the current lexical block/scope. |
| 1037 | `    }` | Closes the current lexical block/scope. |
| 1038 | `}` | Closes the current lexical block/scope. |
