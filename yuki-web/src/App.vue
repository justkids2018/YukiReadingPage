<script setup lang="ts">
import { computed, ref } from 'vue'

type Task = {
  id: string
  status: string
  ocr_text?: string
  lesson_json?: {
    title?: string
    sentences?: Array<{
      text: string
      translation: string
      explanation?: string
    }>
  }
}

const selectedFile = ref<File | null>(null)
const previewUrl = ref('')
const task = ref<Task | null>(null)
const isUploading = ref(false)
const errorMessage = ref('')

const canGenerate = computed(() => task.value?.ocr_text && task.value.id)

function onFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return

  selectedFile.value = file
  previewUrl.value = URL.createObjectURL(file)
  task.value = null
  errorMessage.value = ''
}

async function uploadImage() {
  if (!selectedFile.value) return

  isUploading.value = true
  errorMessage.value = ''

  try {
    const formData = new FormData()
    formData.append('image', selectedFile.value)
    const response = await fetch('/api/tasks', {
      method: 'POST',
      body: formData
    })
    if (!response.ok) throw new Error(await response.text())
    const payload = await response.json()
    await loadTask(payload.data.id)
  } catch (error) {
    errorMessage.value = error instanceof Error ? error.message : '上传失败'
  } finally {
    isUploading.value = false
  }
}

async function loadTask(id: string) {
  const response = await fetch(`/api/tasks/${id}`)
  if (!response.ok) throw new Error(await response.text())
  const payload = await response.json()
  task.value = payload.data
}

async function generateLesson() {
  if (!task.value?.id || !task.value.ocr_text) return

  const response = await fetch(`/api/tasks/${task.value.id}/lesson`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ocr_text: task.value.ocr_text })
  })
  if (!response.ok) {
    errorMessage.value = await response.text()
    return
  }
  const payload = await response.json()
  task.value = payload.data
}
</script>

<template>
  <main class="shell">
    <section class="capture">
      <img class="logo" src="/yuki-reading-logo-v2.png" alt="Yuki Reading" />
      <div class="actions">
        <label class="primary-action">
          拍照
          <input type="file" accept="image/*" capture="environment" @change="onFileChange" />
        </label>
        <label class="secondary-action">
          选择照片
          <input type="file" accept="image/*" @change="onFileChange" />
        </label>
      </div>
      <p class="hint">先识别图片文字，再生成中文解释、重点词和点读内容。</p>
    </section>

    <section v-if="previewUrl" class="preview">
      <img :src="previewUrl" alt="待识别照片" />
      <button :disabled="isUploading" @click="uploadImage">
        {{ isUploading ? '识别中...' : '开始识别' }}
      </button>
    </section>

    <section v-if="task" class="result">
      <div class="result-head">
        <span>任务 {{ task.status }}</span>
        <button :disabled="!canGenerate" @click="generateLesson">生成学习页</button>
      </div>
      <textarea v-model="task.ocr_text" rows="8" aria-label="OCR 识别原文" />

      <div v-if="task.lesson_json" class="lesson">
        <h1>{{ task.lesson_json.title || 'Yuki Lesson' }}</h1>
        <article v-for="(sentence, index) in task.lesson_json.sentences" :key="index">
          <p class="english">{{ sentence.text }}</p>
          <p class="translation">{{ sentence.translation }}</p>
          <p v-if="sentence.explanation" class="explanation">{{ sentence.explanation }}</p>
        </article>
      </div>
    </section>

    <p v-if="errorMessage" class="error">{{ errorMessage }}</p>
  </main>
</template>
