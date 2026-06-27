# Yuki Reading Architecture

## Structure

- `yuki-web`: mobile-first H5/PWA for photo capture, OCR confirmation, and reading.
- `yuki-server`: Rust `axum` API, PostgreSQL persistence, provider orchestration.
- `yuki-admin`: internal task review UI.

## Backend Layers

- `core/entities`: domain objects, currently `LearningTask` and `OcrResult`.
- `core/ports`: repository and provider contracts.
- `core/use_cases`: application workflows such as creating OCR tasks and generating lessons.
- `adapters/http`: HTTP routes and API error mapping.
- `adapters/persistence`: PostgreSQL implementations of repository ports.
- `adapters/providers`: Tencent OCR and DeepSeek implementations.
- `framework`: database initialization and dependency assembly.

## Runtime Flow

1. User takes or selects a photo in `yuki-web`.
2. `yuki-server` creates a learning task and calls OCR.
3. User confirms or edits OCR text.
4. `yuki-server` calls DeepSeek to generate lesson JSON.
5. The frontend renders the lesson and later requests TTS audio assets.

## Provider Boundaries

- `OcrProvider`: Tencent Cloud OCR first, with room to compare other OCR services.
- `LlmProvider`: DeepSeek V4 Flash by default, V4 Pro for difficult layouts.
- `TtsProvider`: service-side TTS, cached by sentence and voice.

The provider layer is deliberately isolated so vendor changes do not affect the H5 or admin UI.
