<script setup>
import { computed, nextTick, ref } from 'vue'
import { t } from '../../../../i18n/index.js'
import { compressImage, imageMarkdown } from '../../../../lib/image.js'
import {
  activeChannel,
  clearReplyTo,
  fail,
  post,
  session,
} from '../../../../stores/session.js'

const text = ref('')
const focused = ref(false)
const textarea = ref(null)
const showTools = ref(true)
const imageInput = ref(null)
const processingImage = ref(false)

const canSend = computed(
  () => text.value.trim().length > 0 && !!activeChannel.value && !session.busy,
)

// Titel und Platzhalter werden erst beim Anzeigen übersetzt, damit ein
// Sprachwechsel ohne Neuladen greift.
const tools = computed(() => [
  { id: 'bold', label: 'B', labelClass: 'bold', title: t('input.bold'), before: '**', after: '**', placeholder: t('input.bold') },
  { id: 'italic', label: 'I', labelClass: 'italic', title: t('input.italic'), before: '*', after: '*', placeholder: t('input.italic') },
  { id: 'code', icon: 'icon-code', title: t('input.code'), before: '`', after: '`', placeholder: t('input.codePlaceholder') },
  { id: 'link', icon: 'icon-link', title: t('input.link'), before: '[', after: '](https://)', placeholder: t('input.linkPlaceholder') },
  { id: 'quote', icon: 'icon-quote', title: t('input.quote'), prefix: '> ' },
  { id: 'list', icon: 'icon-list', title: t('input.list'), prefix: '- ' },
])

function selection() {
  const el = textarea.value
  if (!el) return { start: text.value.length, end: text.value.length }
  return { start: el.selectionStart ?? 0, end: el.selectionEnd ?? 0 }
}

async function restore(start, end) {
  await nextTick()
  const el = textarea.value
  if (!el) return
  el.focus()
  el.setSelectionRange(start, end)
}

async function applyWrap(tool) {
  const el = textarea.value
  if (!el) return
  const { start, end } = selection()
  const selected = text.value.slice(start, end) || tool.placeholder
  const next = text.value.slice(0, start) + tool.before + selected + tool.after + text.value.slice(end)
  text.value = next
  const caretStart = start + tool.before.length
  await restore(caretStart, caretStart + selected.length)
}

async function applyPrefix(tool) {
  const el = textarea.value
  if (!el) return
  const { start, end } = selection()
  const lineStart = text.value.lastIndexOf('\n', start - 1) + 1
  const block = text.value.slice(lineStart, end) || ''
  const lines = block.split('\n')
  const prefixed = lines.map(line => (line.startsWith(tool.prefix) ? line : tool.prefix + line)).join('\n')
  text.value = text.value.slice(0, lineStart) + prefixed + text.value.slice(end)
  await restore(lineStart, lineStart + prefixed.length)
}

function applyTool(tool) {
  if (tool.prefix) applyPrefix(tool)
  else applyWrap(tool)
}

function pickImage() {
  imageInput.value?.click()
}

async function onImageFile(event) {
  const file = event.target.files?.[0]
  event.target.value = ''
  if (!file) return
  processingImage.value = true
  try {
    const { dataUrl } = await compressImage(file)
    const snippet = imageMarkdown(dataUrl)
    const el = textarea.value
    const start = el?.selectionStart ?? text.value.length
    const end = el?.selectionEnd ?? text.value.length
    const before = text.value.slice(0, start)
    const after = text.value.slice(end)
    const lead = before && !before.endsWith('\n') ? '\n' : ''
    const trail = after && !after.startsWith('\n') ? '\n' : ''
    text.value = before + lead + snippet + trail + after
    const caret = before.length + lead.length + snippet.length + trail.length
    await restore(caret, caret)
  } catch (error) {
    fail(error?.message || String(error))
  } finally {
    processingImage.value = false
  }
}

async function send() {
  if (!canSend.value) return
  const body = text.value
  text.value = ''
  const ok = await post(body)
  if (!ok) {
    text.value = body
  }
}

function onEnter(event) {
  if (event.shiftKey) return
  event.preventDefault()
  send()
}
</script>

<template>
  <div class="input-group">
    <div class="composer-shell">
      <div v-if="session.replyTo" class="composer-reply">
        <span class="icon icon-reply" />
        <span class="composer-reply-text">
          {{ t('input.replyTo') }} <strong>{{ session.replyTo.author }}</strong>
          <span v-if="session.replyTo.subject"> · {{ session.replyTo.subject }}</span>
        </span>
        <button class="icon icon-cancel" :title="t('input.discardReply')" @click="clearReplyTo()" />
      </div>

      <div v-if="showTools" class="md-toolbar">
        <button
          v-for="tool in tools"
          :key="tool.id"
          type="button"
          class="md-tool"
          :title="tool.title"
          :disabled="!activeChannel"
          @mousedown.prevent
          @click="applyTool(tool)"
        >
          <span v-if="tool.label" class="md-tool-label" :class="tool.labelClass">{{ tool.label }}</span>
          <span v-else class="icon" :class="tool.icon" />
        </button>
        <button
          type="button"
          class="md-tool"
          :title="t('input.image')"
          :disabled="!activeChannel || processingImage"
          @mousedown.prevent
          @click="pickImage"
        >
          <span class="icon icon-picture" />
        </button>
        <input
          ref="imageInput"
          type="file"
          accept="image/*"
          class="hidden-file"
          @change="onImageFile"
        />
      </div>

      <textarea
        ref="textarea"
        v-model="text"
        rows="2"
        :placeholder="activeChannel
          ? t('input.messageTo', { channel: activeChannel.display_name })
          : t('input.pickGroupFirst')"
        :disabled="!activeChannel || session.busy"
        @focus="focused = true"
        @blur="focused = false"
        @keydown.enter="onEnter"
      />

      <div class="composer-bar">
        <button type="button" class="composer-toggle" @click="showTools = !showTools">
          <span class="icon" :class="showTools ? 'icon-minus-circled' : 'icon-plus-circled'" />
          {{ showTools ? t('input.hideFormat') : t('input.showFormat') }}
        </button>
        <span class="composer-hint-text">{{ t('input.hint') }}</span>
      </div>
    </div>
    <button
        type="button"
        class="sendButton"
        :class="{ 'sendButton-armed': focused && canSend }"
        :disabled="!canSend"
        :title="t('input.send')"
        @click="send"
      >
        <span class="icon icon-paper-plane" />
      </button>
  </div>
</template>
