CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE IF NOT EXISTS learning_tasks (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    status TEXT NOT NULL DEFAULT 'created',
    source_image_name TEXT,
    ocr_text TEXT,
    ocr_blocks JSONB NOT NULL DEFAULT '[]'::jsonb,
    lesson_json JSONB,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_learning_tasks_created_at
    ON learning_tasks (created_at DESC);

CREATE TABLE IF NOT EXISTS lesson_audio_assets (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    task_id UUID NOT NULL REFERENCES learning_tasks(id) ON DELETE CASCADE,
    sentence_index INTEGER NOT NULL,
    voice TEXT NOT NULL,
    audio_url TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (task_id, sentence_index, voice)
);
