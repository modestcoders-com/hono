<script setup>
import { computed, onMounted, ref } from 'vue'
import { t } from '../../../../i18n/index.js'
import {
  joinNostrGroup,
  loadDirectory,
  session,
  shortGroupId,
} from '../../../../stores/session.js'

const loading = ref(false)
const error = ref('')
const copiedId = ref('')

const entries = computed(() => session.directory)

function joined(id) {
  return session.channels.some(channel => channel.name === id)
}

function shortKey(value) {
  if (!value) return ''
  return `${value.slice(0, 10)}…${value.slice(-4)}`
}

async function copyId(id) {
  try {
    await navigator.clipboard.writeText(id)
  } catch {
    // Ohne Clipboard-Berechtigung: klassischer Weg über ein Hilfsfeld.
    const area = document.createElement('textarea')
    area.value = id
    area.style.position = 'fixed'
    area.style.opacity = '0'
    document.body.appendChild(area)
    area.select()
    document.execCommand('copy')
    area.remove()
  }
  copiedId.value = id
  setTimeout(() => {
    if (copiedId.value === id) copiedId.value = ''
  }, 1500)
}

async function refresh() {
  loading.value = true
  error.value = ''
  try {
    await loadDirectory({ refresh: true })
  } catch (e) {
    error.value = e?.message || String(e)
  } finally {
    loading.value = false
  }
}

async function join(entry) {
  try {
    await joinNostrGroup(entry.id)
  } catch (e) {
    error.value = e?.message || String(e)
  }
}

onMounted(refresh)
</script>

<template>
  <div class="content-wrap">
    <div class="content-scroll">
      <div class="chats">
        <div class="chats-header">
          <div class="chats-title">
            <strong>{{ t('directory.title') }}</strong>
            <span v-if="entries.length" class="text-muted">
              {{ entries.length }}
            </span>
          </div>
          <div class="chats-actions">
            <button class="btn btn-default btn-mini" :disabled="loading" @click="refresh">
              <span class="icon icon-arrows-ccw" /> {{ t('directory.refresh') }}
            </button>
          </div>
        </div>

        <p v-if="error" class="group-hint error">{{ error }}</p>

        <div v-if="!entries.length && !loading" class="chats-empty">
          <p class="icon icon-globe big-icon" />
          <strong>{{ t('directory.empty') }}</strong>
          <p>{{ t('directory.emptyText') }}</p>
        </div>

        <div v-else class="directory-cards">
          <article v-for="entry in entries" :key="entry.id" class="directory-card">
            <div class="directory-card-text">
              <div class="directory-card-title">
                <strong>{{ entry.name }}</strong>
                <span v-if="entry.builtin" class="directory-badge">{{ t('directory.builtin') }}</span>
                <span
                  v-if="entry.disputed"
                  class="directory-badge directory-badge-warn"
                  :title="t('directory.disputedHint')"
                >
                  {{ t('directory.disputed') }}
                </span>
              </div>
              <div class="directory-id-row">
                <code class="directory-id" :title="entry.id">{{ shortGroupId(entry.id) }}</code>
                <button
                  class="directory-copy"
                  type="button"
                  :title="t('directory.copy')"
                  @click="copyId(entry.id)"
                >
                  <span :class="copiedId === entry.id ? 'icon icon-check' : 'icon icon-docs'" />
                  {{ copiedId === entry.id ? t('directory.copied') : t('directory.copy') }}
                </button>
              </div>
              <p v-if="entry.about">{{ entry.about }}</p>
              <p v-if="entry.publisher" class="directory-publisher">
                {{ t('directory.by', { key: shortKey(entry.publisher) }) }}
              </p>
            </div>
            <button
              v-if="!joined(entry.id)"
              class="btn btn-primary"
              @click="join(entry)"
            >
              <span class="icon icon-plus" /> {{ t('directory.add') }}
            </button>
            <span v-else class="directory-joined">
              <span class="icon icon-check" /> {{ t('directory.joined') }}
            </span>
          </article>
        </div>

        <p class="group-hint directory-note">{{ t('directory.note') }}</p>
      </div>
    </div>
  </div>
</template>
