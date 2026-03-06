use std::env;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::ptr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use libloading::Library;
use opencv::{
    core::{self, Mat, Point, Rect, Scalar, Size, Vector},
    dnn, highgui, imgproc, objdetect,
    prelude::*,
    videoio,
};

const FEATURE_62_INDICES: [usize; 62] = [
    33, 160, 158, 133, 153, 144, 163, 7, 246, 161, 159, 157, 173, 155, 362, 385, 387, 263, 373,
    380, 381, 382, 398, 384, 386, 388, 466, 249, 1, 2, 98, 327, 168, 197, 195, 5, 4, 45, 275, 440,
    344, 6, 61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291, 308, 324, 318, 402, 317, 14, 87,
    178, 88,
];

const MP_RUNNING_MODE_IMAGE: i32 = 1;
const MP_IMAGE_FORMAT_SRGB: i32 = 1;
const MP_DELEGATE_CPU: i32 = 0;
const MP_DELEGATE_GPU: i32 = 1;

#[derive(Clone, Copy, Debug)]
struct Landmark {
    x: f32,
    y: f32,
    z: f32,
    px: i32,
    py: i32,
}

#[derive(Clone, Debug)]
struct RunConfig {
    show_stdout: bool,
    server_url: Option<String>,
    send_every_n: usize,
    http_timeout_ms: u64,
    camera_index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BaseOptionsC {
    model_asset_buffer: *const c_char,
    model_asset_buffer_count: u32,
    model_asset_path: *const c_char,
    delegate: c_int,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NormalizedLandmarkC {
    x: f32,
    y: f32,
    z: f32,
    has_visibility: bool,
    visibility: f32,
    has_presence: bool,
    presence: f32,
    name: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NormalizedLandmarksC {
    landmarks: *const NormalizedLandmarkC,
    landmarks_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CategoryC {
    index: c_int,
    score: f32,
    category_name: *const c_char,
    display_name: *const c_char,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CategoriesC {
    categories: *const CategoryC,
    categories_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MatrixC {
    rows: u32,
    cols: u32,
    data: *const f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FaceLandmarkerResultC {
    face_landmarks: *const NormalizedLandmarksC,
    face_landmarks_count: u32,
    face_blendshapes: *const CategoriesC,
    face_blendshapes_count: u32,
    facial_transformation_matrixes: *const MatrixC,
    facial_transformation_matrixes_count: u32,
}

type FaceResultCallback =
    Option<unsafe extern "C" fn(c_int, *const FaceLandmarkerResultC, *mut c_void, i64)>;

#[repr(C)]
#[derive(Clone, Copy)]
struct FaceLandmarkerOptionsC {
    base_options: BaseOptionsC,
    running_mode: c_int,
    num_faces: c_int,
    min_face_detection_confidence: f32,
    min_face_presence_confidence: f32,
    min_tracking_confidence: f32,
    output_face_blendshapes: bool,
    output_facial_transformation_matrixes: bool,
    result_callback: FaceResultCallback,
}

type MpErrorFreeFn = unsafe extern "C" fn(*mut c_void);
type MpImageCreateFromUint8DataFn = unsafe extern "C" fn(
    c_int,
    c_int,
    c_int,
    *const u8,
    c_int,
    *mut *mut c_void,
    *mut *mut c_char,
) -> c_int;
type MpImageFreeFn = unsafe extern "C" fn(*mut c_void);
type MpFaceLandmarkerCreateFn = unsafe extern "C" fn(
    *const FaceLandmarkerOptionsC,
    *mut *mut c_void,
    *mut *mut c_char,
) -> c_int;
type MpFaceLandmarkerDetectImageFn = unsafe extern "C" fn(
    *mut c_void,
    *mut c_void,
    *const c_void,
    *mut FaceLandmarkerResultC,
    *mut *mut c_char,
) -> c_int;
type MpFaceLandmarkerCloseResultFn = unsafe extern "C" fn(*mut FaceLandmarkerResultC);
type MpFaceLandmarkerCloseFn = unsafe extern "C" fn(*mut c_void, *mut *mut c_char) -> c_int;

struct MediaPipeApi {
    _lib: Library,
    mp_error_free: MpErrorFreeFn,
    mp_image_create_from_uint8: MpImageCreateFromUint8DataFn,
    mp_image_free: MpImageFreeFn,
    mp_face_landmarker_create: MpFaceLandmarkerCreateFn,
    mp_face_landmarker_detect_image: MpFaceLandmarkerDetectImageFn,
    mp_face_landmarker_close_result: MpFaceLandmarkerCloseResultFn,
    mp_face_landmarker_close: MpFaceLandmarkerCloseFn,
}

struct MediaPipeLandmarker {
    api: MediaPipeApi,
    handle: *mut c_void,
}

fn env_bool(name: &str, default: bool) -> bool {
    match env::var(name).ok().as_deref() {
        Some("1") | Some("true") | Some("TRUE") | Some("yes") | Some("YES") => true,
        Some("0") | Some("false") | Some("FALSE") | Some("no") | Some("NO") => false,
        _ => default,
    }
}

fn env_usize(name: &str, default: usize) -> usize {
    env::var(name)
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(default)
}

fn env_i32(name: &str, default: i32) -> i32 {
    env::var(name)
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(default)
}

fn env_u64(name: &str, default: u64) -> u64 {
    env::var(name)
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(default)
}

fn first_existing(paths: &[&str]) -> Option<PathBuf> {
    paths
        .iter()
        .map(Path::new)
        .find(|p| p.exists())
        .map(Path::to_path_buf)
}

fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.contains(&path) {
        paths.push(path);
    }
}

fn add_venv_mediapipe_candidates(base_venv: &Path, paths: &mut Vec<PathBuf>) {
    for py_ver in ["3.13", "3.12", "3.11", "3.10", "3.9"] {
        push_unique_path(
            paths,
            base_venv
                .join("lib")
                .join(format!("python{py_ver}"))
                .join("site-packages/mediapipe/tasks/c/libmediapipe.dylib"),
        );
    }
}

fn mediapipe_delegate_candidates() -> Vec<i32> {
    let spec = env::var("EYE_TRACKING_MEDIAPIPE_DELEGATE")
        .unwrap_or_else(|_| "auto".to_string())
        .to_ascii_lowercase();

    match spec.as_str() {
        "cpu" => vec![MP_DELEGATE_CPU],
        "gpu" => vec![MP_DELEGATE_GPU],
        "auto" | "try_all" => vec![MP_DELEGATE_CPU, MP_DELEGATE_GPU],
        _ => match spec.parse::<i32>() {
            Ok(v) => vec![v],
            Err(_) => vec![MP_DELEGATE_CPU, MP_DELEGATE_GPU],
        },
    }
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn largest_rect(rects: &Vector<Rect>) -> Option<Rect> {
    let mut best: Option<Rect> = None;
    let mut best_area = 0_i64;
    for rect in rects {
        let area = i64::from(rect.width) * i64::from(rect.height);
        if area > best_area {
            best_area = area;
            best = Some(rect);
        }
    }
    best
}

fn clamp_rect(mut r: Rect, frame_w: i32, frame_h: i32) -> Rect {
    if r.x < 0 {
        r.width += r.x;
        r.x = 0;
    }
    if r.y < 0 {
        r.height += r.y;
        r.y = 0;
    }
    if r.x + r.width > frame_w {
        r.width = frame_w - r.x;
    }
    if r.y + r.height > frame_h {
        r.height = frame_h - r.y;
    }
    if r.width < 1 {
        r.width = 1;
    }
    if r.height < 1 {
        r.height = 1;
    }
    r
}

fn expanded_square_rect(face: Rect, frame_w: i32, frame_h: i32, scale: f32) -> Rect {
    let cx = face.x as f32 + face.width as f32 * 0.5;
    let cy = face.y as f32 + face.height as f32 * 0.5;
    let side = (face.width.max(face.height) as f32 * scale).round() as i32;
    let side = side.max(1);
    let x = (cx.round() as i32) - side / 2;
    let y = (cy.round() as i32) - side / 2;
    clamp_rect(Rect::new(x, y, side, side), frame_w, frame_h)
}

fn decode_468_landmarks(
    outs: &Vector<Mat>,
    roi: Rect,
    frame_w: i32,
    frame_h: i32,
) -> Result<Vec<Landmark>> {
    let mut chosen: Option<Vec<f32>> = None;
    for out in outs {
        if out.typ() != core::CV_32F {
            continue;
        }
        let data = out.data_typed::<f32>()?;
        if data.len() >= 468 * 3 {
            chosen = Some(data.to_vec());
            break;
        }
    }

    let data = chosen.context("No usable landmark output tensor from face_landmark.tflite")?;

    let mut max_abs_xy = 0.0_f32;
    for i in 0..468 {
        max_abs_xy = max_abs_xy.max(data[i * 3].abs()).max(data[i * 3 + 1].abs());
    }

    let coord_scale = if max_abs_xy <= 2.0 { 1.0 } else { 192.0 };

    let mut landmarks = Vec::with_capacity(468);
    for i in 0..468 {
        let x_norm = data[i * 3] / coord_scale;
        let y_norm = data[i * 3 + 1] / coord_scale;
        let z_norm = data[i * 3 + 2] / coord_scale;

        let px = (roi.x as f32 + x_norm * roi.width as f32).round() as i32;
        let py = (roi.y as f32 + y_norm * roi.height as f32).round() as i32;
        let px = px.clamp(0, frame_w.saturating_sub(1));
        let py = py.clamp(0, frame_h.saturating_sub(1));

        landmarks.push(Landmark {
            x: x_norm,
            y: y_norm,
            z: z_norm,
            px,
            py,
        });
    }
    Ok(landmarks)
}

fn build_payload_json(
    frame_id: u64,
    detected: bool,
    img_w: i32,
    img_h: i32,
    landmarks: &[Landmark],
) -> String {
    let mut out = String::with_capacity(4096);
    out.push('{');

    if !detected || landmarks.is_empty() {
        out.push_str(&format!(
            "\"frame_id\":{},\"timestamp_ms\":{},\"detected\":false,\"image_width\":{},\"image_height\":{},\"landmark_count\":0,\"feature_count\":0,\"features\":[]",
            frame_id,
            now_ms(),
            img_w,
            img_h
        ));
        out.push('}');
        return out;
    }

    out.push_str(&format!(
        "\"frame_id\":{},\"timestamp_ms\":{},\"detected\":true,\"image_width\":{},\"image_height\":{},\"landmark_count\":{},\"feature_count\":{},\"features\":[",
        frame_id,
        now_ms(),
        img_w,
        img_h,
        landmarks.len(),
        FEATURE_62_INDICES.len()
    ));

    for (i, idx) in FEATURE_62_INDICES.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if let Some(lm) = landmarks.get(*idx) {
            out.push_str(&format!(
                "{{\"id\":{},\"x\":{:.6},\"y\":{:.6},\"z\":{:.6},\"px\":{},\"py\":{}}}",
                idx, lm.x, lm.y, lm.z, lm.px, lm.py
            ));
        } else {
            out.push_str(&format!(
                "{{\"id\":{},\"x\":null,\"y\":null,\"z\":null,\"px\":null,\"py\":null}}",
                idx
            ));
        }
    }

    out.push_str("]}");
    out
}

fn parse_http_url(url: &str) -> Option<(String, u16, String)> {
    let rest = url.strip_prefix("http://")?;
    let (host_port, path) = match rest.split_once('/') {
        Some((hp, p)) => (hp, format!("/{}", p)),
        None => (rest, "/".to_string()),
    };
    let (host, port) = match host_port.split_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().ok()?),
        None => (host_port.to_string(), 80),
    };
    Some((host, port, path))
}

fn post_json_http(url: &str, body: &str, timeout_ms: u64) -> Result<()> {
    let (host, port, path) = parse_http_url(url).with_context(|| {
        format!(
            "Unsupported URL '{}'. Only plain http://host:port/path is supported",
            url
        )
    })?;

    let mut stream = TcpStream::connect((host.as_str(), port))
        .with_context(|| format!("Failed to connect to {}:{}", host, port))?;
    stream.set_write_timeout(Some(Duration::from_millis(timeout_ms)))?;
    stream.set_read_timeout(Some(Duration::from_millis(timeout_ms)))?;

    let request = format!(
        "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        path,
        host,
        body.len(),
        body
    );
    stream.write_all(request.as_bytes())?;

    let mut sink = [0_u8; 256];
    let _ = stream.read(&mut sink);
    Ok(())
}

fn emit_payload(cfg: &RunConfig, payload: &str) {
    if cfg.show_stdout {
        println!("{payload}");
    }
    if let Some(url) = &cfg.server_url {
        if let Err(e) = post_json_http(url, payload, cfg.http_timeout_ms) {
            eprintln!("Feature POST failed: {e}");
        }
    }
}

fn open_camera(camera_index: i32) -> Result<videoio::VideoCapture> {
    let backend = if cfg!(target_os = "macos") {
        videoio::CAP_AVFOUNDATION
    } else {
        videoio::CAP_ANY
    };
    let mut cam = videoio::VideoCapture::new(camera_index, backend)?;
    if !cam.is_opened()? {
        cam = videoio::VideoCapture::new(camera_index, videoio::CAP_ANY)?;
    }
    if !cam.is_opened()? {
        bail!("Camera {} could not be opened", camera_index);
    }
    Ok(cam)
}

fn draw_62_points(frame: &mut Mat, landmarks: &[Landmark]) -> Result<()> {
    for idx in FEATURE_62_INDICES {
        if let Some(lm) = landmarks.get(idx) {
            imgproc::circle(
                frame,
                Point::new(lm.px, lm.py),
                2,
                Scalar::new(0.0, 255.0, 255.0, 0.0),
                -1,
                imgproc::LINE_AA,
                0,
            )?;
        }
    }
    Ok(())
}

fn load_symbol<T: Copy>(lib: &Library, name: &[u8]) -> Result<T> {
    // SAFETY: symbol type and name are validated by local definitions aligned with MediaPipe C API.
    let sym = unsafe { lib.get::<T>(name)? };
    Ok(*sym)
}

impl MediaPipeApi {
    fn load() -> Result<Self> {
        let mut candidates = Vec::new();
        if let Ok(path) = env::var("MEDIAPIPE_LIB_PATH") {
            if !path.trim().is_empty() {
                push_unique_path(&mut candidates, PathBuf::from(path));
            }
        }

        // Prefer project-local virtualenv first, then pyenv installs.
        add_venv_mediapipe_candidates(Path::new(".venv"), &mut candidates);

        if let Ok(home) = env::var("HOME") {
            add_venv_mediapipe_candidates(
                &Path::new(&home).join("Desktop/Rust-Eye-Tracking/eye_tracking/.venv"),
                &mut candidates,
            );

            let pyenv_versions = Path::new(&home).join(".pyenv/versions");
            if let Ok(entries) = fs::read_dir(&pyenv_versions) {
                for entry in entries.flatten() {
                    let version_dir = entry.path();
                    if !version_dir.is_dir() {
                        continue;
                    }
                    add_venv_mediapipe_candidates(&version_dir, &mut candidates);

                    let py_lib_root = version_dir.join("lib");
                    if let Ok(py_lib_entries) = fs::read_dir(py_lib_root) {
                        for py_lib_entry in py_lib_entries.flatten() {
                            let py_lib_dir = py_lib_entry.path();
                            let Some(name) = py_lib_dir.file_name().and_then(|x| x.to_str()) else {
                                continue;
                            };
                            if !name.starts_with("python") {
                                continue;
                            }
                            push_unique_path(
                                &mut candidates,
                                py_lib_dir
                                    .join("site-packages/mediapipe/tasks/c/libmediapipe.dylib"),
                            );
                        }
                    }
                }
            }
        }

        let lib_path = candidates.into_iter().find(|p| p.exists()).context(
            "Could not locate libmediapipe.dylib. Set MEDIAPIPE_LIB_PATH to the full library path.",
        )?;
        eprintln!("MediaPipe dylib: {}", lib_path.display());

        // SAFETY: loading a dynamic library from an explicit user/system path.
        let lib = unsafe { Library::new(&lib_path) }
            .with_context(|| format!("Failed to load {}", lib_path.display()))?;

        Ok(Self {
            mp_error_free: load_symbol(&lib, b"MpErrorFree\0")?,
            mp_image_create_from_uint8: load_symbol(&lib, b"MpImageCreateFromUint8Data\0")?,
            mp_image_free: load_symbol(&lib, b"MpImageFree\0")?,
            mp_face_landmarker_create: load_symbol(&lib, b"MpFaceLandmarkerCreate\0")?,
            mp_face_landmarker_detect_image: load_symbol(&lib, b"MpFaceLandmarkerDetectImage\0")?,
            mp_face_landmarker_close_result: load_symbol(&lib, b"MpFaceLandmarkerCloseResult\0")?,
            mp_face_landmarker_close: load_symbol(&lib, b"MpFaceLandmarkerClose\0")?,
            _lib: lib,
        })
    }
}

fn mp_take_error(api: &MediaPipeApi, err: *mut c_char) -> String {
    if err.is_null() {
        return String::new();
    }
    // SAFETY: `err` is owned by MediaPipe and valid until MpErrorFree.
    let msg = unsafe { CStr::from_ptr(err) }
        .to_string_lossy()
        .into_owned();
    // SAFETY: freeing MediaPipe-allocated error message.
    unsafe { (api.mp_error_free)(err as *mut c_void) };
    msg
}

fn mp_status_to_result(
    api: &MediaPipeApi,
    status: i32,
    err: *mut c_char,
    context: &str,
) -> Result<()> {
    let err_text = mp_take_error(api, err);

    if status == 0 {
        return Ok(());
    }

    if err_text.is_empty() {
        bail!("{} failed with status {}", context, status);
    }
    bail!("{} failed with status {}: {}", context, status, err_text);
}

impl MediaPipeLandmarker {
    fn resolve_model_path() -> Result<PathBuf> {
        if let Ok(p) = env::var("EYE_TRACKING_FACE_LANDMARKER_MODEL") {
            let pb = PathBuf::from(p);
            if pb.exists() {
                return Ok(pb);
            }
        }

        let mut candidates = vec![
            PathBuf::from("models/face_landmarker.task"),
            PathBuf::from("face_landmarker.task"),
            PathBuf::from("models/face_landmarker_v2_with_blendshapes.task"),
            PathBuf::from("models/face_landmarker_v2.task"),
            PathBuf::from("models/face_landmarker_with_blendshapes.task"),
        ];
        if let Ok(read_dir) = std::fs::read_dir("models") {
            for entry in read_dir.flatten() {
                let path = entry.path();
                if let Some(name) = path.file_name().and_then(|x| x.to_str()) {
                    if name.starts_with("face_landmarker") && name.ends_with(".task") {
                        candidates.push(path);
                    }
                }
            }
        }

        candidates
            .into_iter()
            .find(|p| p.exists())
            .context("No MediaPipe Face Landmarker .task model found")
    }

    fn new() -> Result<Self> {
        let model_path = Self::resolve_model_path()?;
        let api = MediaPipeApi::load()?;

        let model_cstr = CString::new(model_path.to_string_lossy().as_bytes())
            .context("Model path contains invalid interior null byte")?;
        eprintln!("MediaPipe task model: {}", model_path.display());

        let delegates = mediapipe_delegate_candidates();
        let mut last_error = String::new();

        for delegate in delegates {
            let base_options = BaseOptionsC {
                model_asset_buffer: ptr::null(),
                model_asset_buffer_count: 0,
                model_asset_path: model_cstr.as_ptr(),
                delegate,
            };
            let options = FaceLandmarkerOptionsC {
                base_options,
                running_mode: MP_RUNNING_MODE_IMAGE,
                num_faces: 1,
                min_face_detection_confidence: 0.5,
                min_face_presence_confidence: 0.5,
                min_tracking_confidence: 0.5,
                output_face_blendshapes: false,
                output_facial_transformation_matrixes: false,
                result_callback: None,
            };

            let mut handle: *mut c_void = ptr::null_mut();
            let mut err: *mut c_char = ptr::null_mut();
            // SAFETY: calling C API with valid pointers and C-compatible structs.
            let status =
                unsafe { (api.mp_face_landmarker_create)(&options, &mut handle, &mut err) };

            if status == 0 && !handle.is_null() {
                eprintln!("MediaPipe FaceLandmarker initialized with delegate={delegate}.");
                return Ok(Self { api, handle });
            }

            let err_text = mp_take_error(&api, err);
            if err_text.is_empty() {
                last_error = format!("delegate={delegate}: status={status}");
            } else {
                last_error = format!("delegate={delegate}: {err_text}");
            }
            eprintln!("MediaPipe init failed ({last_error})");
        }

        if last_error.contains("kGpuService") || last_error.contains("NSOpenGLPixelFormat") {
            bail!(
                "MpFaceLandmarkerCreate failed due MediaPipe GPU service initialization on this macOS runtime ({last_error})"
            );
        }
        bail!("MpFaceLandmarkerCreate failed ({last_error})")
    }

    fn detect(&self, rgb_frame: &Mat) -> Result<Vec<Landmark>> {
        let width = rgb_frame.cols();
        let height = rgb_frame.rows();
        let step = rgb_frame.step1(0)? as i32;
        let bytes = rgb_frame.data_bytes()?;

        let mut image_ptr: *mut c_void = ptr::null_mut();
        let mut err: *mut c_char = ptr::null_mut();
        // SAFETY: passing valid image buffer pointers from OpenCV Mat.
        let status = unsafe {
            (self.api.mp_image_create_from_uint8)(
                MP_IMAGE_FORMAT_SRGB,
                width,
                height,
                bytes.as_ptr(),
                step,
                &mut image_ptr,
                &mut err,
            )
        };
        mp_status_to_result(&self.api, status, err, "MpImageCreateFromUint8Data")?;
        if image_ptr.is_null() {
            bail!("MpImageCreateFromUint8Data returned null image");
        }

        let mut result = FaceLandmarkerResultC {
            face_landmarks: ptr::null(),
            face_landmarks_count: 0,
            face_blendshapes: ptr::null(),
            face_blendshapes_count: 0,
            facial_transformation_matrixes: ptr::null(),
            facial_transformation_matrixes_count: 0,
        };
        let mut err_detect: *mut c_char = ptr::null_mut();
        // SAFETY: calling detect with valid landmarker handle and image pointer.
        let detect_status = unsafe {
            (self.api.mp_face_landmarker_detect_image)(
                self.handle,
                image_ptr,
                ptr::null(),
                &mut result,
                &mut err_detect,
            )
        };

        let detect_res = mp_status_to_result(
            &self.api,
            detect_status,
            err_detect,
            "MpFaceLandmarkerDetectImage",
        );
        if let Err(e) = detect_res {
            // SAFETY: free image allocated by MediaPipe.
            unsafe { (self.api.mp_image_free)(image_ptr) };
            return Err(e);
        }

        let mut landmarks = Vec::new();
        if !result.face_landmarks.is_null() && result.face_landmarks_count > 0 {
            // SAFETY: pointers are valid until MpFaceLandmarkerCloseResult is called.
            let faces = unsafe {
                std::slice::from_raw_parts(
                    result.face_landmarks,
                    result.face_landmarks_count as usize,
                )
            };
            let first_face = &faces[0];
            if !first_face.landmarks.is_null() && first_face.landmarks_count > 0 {
                // SAFETY: pointers are valid per result struct contract.
                let raw = unsafe {
                    std::slice::from_raw_parts(
                        first_face.landmarks,
                        first_face.landmarks_count as usize,
                    )
                };
                landmarks.reserve(raw.len());
                for lm in raw {
                    let px = (lm.x * width as f32).round() as i32;
                    let py = (lm.y * height as f32).round() as i32;
                    landmarks.push(Landmark {
                        x: lm.x,
                        y: lm.y,
                        z: lm.z,
                        px: px.clamp(0, width.saturating_sub(1)),
                        py: py.clamp(0, height.saturating_sub(1)),
                    });
                }
            }
        }

        // SAFETY: free result/image allocated by MediaPipe C API.
        unsafe {
            (self.api.mp_face_landmarker_close_result)(&mut result);
            (self.api.mp_image_free)(image_ptr);
        }
        Ok(landmarks)
    }
}

impl Drop for MediaPipeLandmarker {
    fn drop(&mut self) {
        if self.handle.is_null() {
            return;
        }
        let mut err: *mut c_char = ptr::null_mut();
        // SAFETY: closing valid MediaPipe landmarker handle during drop.
        let status = unsafe { (self.api.mp_face_landmarker_close)(self.handle, &mut err) };
        if status != 0 {
            let msg = if err.is_null() {
                format!("status {}", status)
            } else {
                // SAFETY: err pointer is valid until freed.
                let text = unsafe { CStr::from_ptr(err) }
                    .to_string_lossy()
                    .into_owned();
                // SAFETY: freeing error string from MediaPipe allocator.
                unsafe { (self.api.mp_error_free)(err as *mut c_void) };
                text
            };
            eprintln!("MediaPipe close warning: {msg}");
        }
        self.handle = ptr::null_mut();
    }
}

fn run_mediapipe_backend(cfg: &RunConfig) -> Result<()> {
    let landmarker = MediaPipeLandmarker::new()?;
    let mut cam = open_camera(cfg.camera_index)?;

    highgui::named_window("Eye Tracking (Rust + MediaPipe)", highgui::WINDOW_AUTOSIZE)?;

    let mut frame = Mat::default();
    let mut rgb = Mat::default();
    let mut frame_id: u64 = 0;

    loop {
        cam.read(&mut frame)?;
        if frame.empty() {
            continue;
        }
        frame_id = frame_id.saturating_add(1);

        imgproc::cvt_color(
            &frame,
            &mut rgb,
            imgproc::COLOR_BGR2RGB,
            0,
            core::AlgorithmHint::ALGO_HINT_DEFAULT,
        )?;

        let landmarks = landmarker.detect(&rgb)?;
        let detected = !landmarks.is_empty();

        if detected {
            draw_62_points(&mut frame, &landmarks)?;
            imgproc::put_text(
                &mut frame,
                &format!(
                    "MediaPipe: {} landmarks (showing {})",
                    landmarks.len(),
                    FEATURE_62_INDICES.len()
                ),
                Point::new(10, 24),
                imgproc::FONT_HERSHEY_SIMPLEX,
                0.6,
                Scalar::new(255.0, 255.0, 0.0, 0.0),
                2,
                imgproc::LINE_AA,
                false,
            )?;
        } else {
            imgproc::put_text(
                &mut frame,
                "No face detected",
                Point::new(10, 24),
                imgproc::FONT_HERSHEY_SIMPLEX,
                0.6,
                Scalar::new(0.0, 0.0, 255.0, 0.0),
                2,
                imgproc::LINE_AA,
                false,
            )?;
        }

        if (frame_id as usize).is_multiple_of(cfg.send_every_n) {
            let payload =
                build_payload_json(frame_id, detected, frame.cols(), frame.rows(), &landmarks);
            emit_payload(cfg, &payload);
        }

        highgui::imshow("Eye Tracking (Rust + MediaPipe)", &frame)?;
        let key = highgui::wait_key(1)?;
        if key == 27 {
            break;
        }
    }

    Ok(())
}

fn run_opencv_backend(cfg: &RunConfig) -> Result<()> {
    let cascade_path = first_existing(&[
        "haarcascade_frontalface_default.xml",
        "models/haarcascade_frontalface_default.xml",
    ])
    .context("Missing haarcascade_frontalface_default.xml")?;
    let model_path = first_existing(&["models/face_landmark.tflite", "face_landmark.tflite"])
        .context("Missing face_landmark.tflite model")?;

    let mut face_cascade = objdetect::CascadeClassifier::new(
        cascade_path
            .to_str()
            .context("Cascade path is not valid UTF-8")?,
    )?;
    let mut net = dnn::read_net_from_tf_lite(
        model_path
            .to_str()
            .context("Model path is not valid UTF-8")?,
    )?;
    net.set_preferable_backend(dnn::DNN_BACKEND_OPENCV)?;
    net.set_preferable_target(dnn::DNN_TARGET_CPU)?;

    let mut cam = open_camera(cfg.camera_index)?;
    highgui::named_window("Eye Tracking (Rust + OpenCV)", highgui::WINDOW_AUTOSIZE)?;

    let mut frame = Mat::default();
    let mut gray = Mat::default();
    let mut frame_id: u64 = 0;

    loop {
        cam.read(&mut frame)?;
        if frame.empty() {
            continue;
        }
        frame_id = frame_id.saturating_add(1);

        let frame_w = frame.cols();
        let frame_h = frame.rows();

        imgproc::cvt_color(
            &frame,
            &mut gray,
            imgproc::COLOR_BGR2GRAY,
            0,
            core::AlgorithmHint::ALGO_HINT_DEFAULT,
        )?;
        let mut faces = Vector::<Rect>::new();
        face_cascade.detect_multi_scale(
            &gray,
            &mut faces,
            1.1,
            3,
            objdetect::CASCADE_SCALE_IMAGE,
            Size::new(80, 80),
            Size::new(0, 0),
        )?;

        let mut landmarks: Vec<Landmark> = Vec::new();

        if let Some(face) = largest_rect(&faces) {
            let roi = expanded_square_rect(face, frame_w, frame_h, 1.55);
            let crop = Mat::roi(&frame, roi)?;
            let blob = dnn::blob_from_image(
                &crop,
                1.0 / 255.0,
                Size::new(192, 192),
                Scalar::default(),
                true,
                false,
                core::CV_32F,
            )?;
            net.set_input(&blob, "", 1.0, Scalar::default())?;
            let out_names = net.get_unconnected_out_layers_names()?;
            let mut outs = Vector::<Mat>::new();
            net.forward(&mut outs, &out_names)?;

            landmarks = decode_468_landmarks(&outs, roi, frame_w, frame_h)?;

            imgproc::rectangle(
                &mut frame,
                roi,
                Scalar::new(0.0, 255.0, 0.0, 0.0),
                2,
                imgproc::LINE_8,
                0,
            )?;
            draw_62_points(&mut frame, &landmarks)?;

            imgproc::put_text(
                &mut frame,
                "OpenCV DNN: Landmarks 468 (showing 62)",
                Point::new(10, 24),
                imgproc::FONT_HERSHEY_SIMPLEX,
                0.6,
                Scalar::new(255.0, 255.0, 0.0, 0.0),
                2,
                imgproc::LINE_AA,
                false,
            )?;
        } else {
            imgproc::put_text(
                &mut frame,
                "No face detected",
                Point::new(10, 24),
                imgproc::FONT_HERSHEY_SIMPLEX,
                0.6,
                Scalar::new(0.0, 0.0, 255.0, 0.0),
                2,
                imgproc::LINE_AA,
                false,
            )?;
        }

        if (frame_id as usize).is_multiple_of(cfg.send_every_n) {
            let detected = !landmarks.is_empty();
            let payload = build_payload_json(frame_id, detected, frame_w, frame_h, &landmarks);
            emit_payload(cfg, &payload);
        }

        highgui::imshow("Eye Tracking (Rust + OpenCV)", &frame)?;
        let key = highgui::wait_key(1)?;
        if key == 27 {
            break;
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    let cfg = RunConfig {
        show_stdout: env_bool("EYE_TRACKING_FEATURES_STDOUT", true),
        server_url: env::var("EYE_TRACKING_FEATURES_SERVER_URL").ok(),
        send_every_n: env_usize("EYE_TRACKING_FEATURES_SEND_EVERY_N", 1),
        http_timeout_ms: env_u64("EYE_TRACKING_FEATURES_HTTP_TIMEOUT_MS", 250),
        camera_index: env_i32("EYE_TRACKING_CAMERA_INDEX", 0),
    };

    let backend = env::var("EYE_TRACKING_BACKEND").unwrap_or_else(|_| "mediapipe".to_string());
    let strict = backend.eq_ignore_ascii_case("mediapipe_strict");

    if backend.eq_ignore_ascii_case("opencv") {
        return run_opencv_backend(&cfg);
    }

    match run_mediapipe_backend(&cfg) {
        Ok(()) => Ok(()),
        Err(e) => {
            if strict {
                return Err(e).context("MediaPipe strict mode is enabled");
            }
            eprintln!("MediaPipe backend failed: {e}");
            eprintln!("Falling back to OpenCV DNN backend.");
            run_opencv_backend(&cfg)
        }
    }
}
