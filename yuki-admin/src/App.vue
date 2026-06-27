<script setup lang="ts">
import { onMounted, ref } from 'vue'

type Task = {
  id: string
  status: string
  source_image_name?: string
  ocr_text?: string
  created_at: string
}

const tasks = ref<Task[]>([])
const errorMessage = ref('')

async function loadTasks() {
  try {
    const response = await fetch('/api/tasks')
    if (!response.ok) throw new Error(await response.text())
    const payload = await response.json()
    tasks.value = payload.data
  } catch (error) {
    errorMessage.value = error instanceof Error ? error.message : '加载失败'
  }
}

onMounted(loadTasks)
</script>

<template>
  <main class="admin">
    <header>
      <div>
        <span class="eyebrow">Yuki Admin</span>
        <h1>识别任务</h1>
      </div>
      <button @click="loadTasks">刷新</button>
    </header>

    <table>
      <thead>
        <tr>
          <th>时间</th>
          <th>状态</th>
          <th>图片</th>
          <th>识别原文</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="task in tasks" :key="task.id">
          <td>{{ new Date(task.created_at).toLocaleString() }}</td>
          <td>{{ task.status }}</td>
          <td>{{ task.source_image_name || '-' }}</td>
          <td>{{ task.ocr_text || '-' }}</td>
        </tr>
      </tbody>
    </table>

    <p v-if="errorMessage" class="error">{{ errorMessage }}</p>
  </main>
</template>
