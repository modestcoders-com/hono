<script setup>
import { computed, nextTick, ref } from 'vue'
import {
  activeChannel,
  clearReplyTo,
  post,
  session,
} from '../../../../stores/session.js'

const text = ref('')
const focused = ref(false)
const textarea = ref(null)
const showTools = ref(true)

const canSend = computed(
  () => text.value.trim().length > 0 && !!activeChannel.value && !session.busy,
)

const tools = [
  { id: 'bold', label: 'B', labelClass: 'bold', title: 'Fett', before: '**', after: '**', placeholder: 'fett' },
  { id: 'italic', label: 'I', labelClass: 'italic', title: 'Kursiv', before: '*', after: '*', placeholder: 'kursiv' },
  { id: 'code', icon: 'icon-code', title: 'Code', before: '`', after: '`', placeholder: 'code' },
  { id: 'link', icon: 'icon-link', title: 'Link', before: '[', after: '](https://)', placeholder: 'Linktext' },
  { id: 'quote', icon: 'icon-quote', title: 'Zitat', prefix: '> ' },
  { id: 'list', icon: 'icon-list', title: 'Liste', prefix: '- ' },
]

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
  <div class="composer">
    <div class="composer-shell">
      <div v-if="session.replyTo" class="composer-reply">
        <span class="icon icon-reply" />
        <span class="composer-reply-text">
          Antwort an <strong>{{ session.replyTo.author }}</strong>
          <span v-if="session.replyTo.subject"> · {{ session.replyTo.subject }}</span>
        </span>
        <button class="icon icon-cancel" title="Antwort verwerfen" @click="clearReplyTo()" />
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
      </div>

      <textarea
        ref="textarea"
        v-model="text"
        class="post-textarea"
        rows="2"
        :placeholder="activeChannel
          ? `Nachricht an ${activeChannel.display_name} …`
          : 'Zuerst eine Gruppe auswählen'"
        :disabled="!activeChannel || session.busy"
        @focus="focused = true"
        @blur="focused = false"
        @keydown.enter="onEnter"
      />

      <div class="composer-bar">
        <button type="button" class="composer-toggle" @click="showTools = !showTools">
          <span class="icon" :class="showTools ? 'icon-minus-circled' : 'icon-plus-circled'" />
          {{ showTools ? 'Formatierung ausblenden' : 'Formatierung einblenden' }}
        </button>
        <span class="composer-hint-text">Enter sendet · Shift+Enter neue Zeile</span>
        <button
          type="button"
          class="sendButton"
          :class="{ 'sendButton-armed': focused && canSend }"
          :disabled="!canSend"
          title="Senden (Enter)"
          @click="send"
        >
          <span class="icon icon-paper-plane" />
        </button>
      </div>
    </div>
  </div>
</template>
