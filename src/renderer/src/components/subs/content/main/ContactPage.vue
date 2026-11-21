<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import Avatar from '../../../Avatar.vue'
import MarkdownText from '../../../MarkdownText.vue'
import { errorText, invoke } from '../../../../services/api.js'
import { fail, session } from '../../../../stores/session.js'

const notes = ref([])
const loading = ref(false)
const error = ref('')

const contact = computed(() => session.selectedContact)
const isSelf = computed(() => contact.value?.is_self)

async function load() {
  const current = contact.value
  if (!current) return
  if (session.transport !== 'nostr') {
    notes.value = []
    error.value = 'Kontakte gehören zu Nostr.'
    loading.value = false
    return
  }
  loading.value = true
  error.value = ''
  try {
    notes.value = await invoke('nostr_fetch_author', {
      publicKey: current.address,
      limit: 30,
    })
  } catch (err) {
    error.value = errorText(err)
    notes.value = []
  } finally {
    loading.value = false
  }
}

onMounted(load)
watch(() => session.selectedContact?.address, load)

function when(value) {
  const parsed = new Date(value * 1000)
  if (Number.isNaN(parsed.getTime())) return ''
  return parsed.toLocaleString('de-DE', {
    day: '2-digit',
    month: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })
}
</script>

<template>
  <div class="content-wrap">
    <div class="content-scroll">
      <div v-if="!contact" class="chats-empty">
        <p class="icon icon-users big-icon" />
        <strong>Kein Kontakt gewählt</strong>
        <p>Wähle links jemanden aus der Liste.</p>
      </div>

      <div v-else class="profile-page">
        <div class="profile-cover">
          <Avatar :src="contact.avatar" :size="96" :alt="contact.name || contact.address" />
          <div class="profile-identity">
            <strong>{{ contact.name || contact.address.slice(0, 12) }}</strong>
            <code class="identity-value">{{ contact.address }}</code>
          </div>
        </div>

        <p v-if="isSelf" class="profile-hint">
          Das ist deine eigene Seite. Beiträge veröffentlichst du über „Home“.
        </p>

        <h4 class="profile-section">Beiträge</h4>

        <p v-if="loading" class="text-muted">Lädt …</p>
        <p v-else-if="error" class="group-hint error">{{ error }}</p>
        <p v-else-if="!notes.length" class="text-muted">
          Noch keine Beiträge gefunden. Ohne erreichbares Relais bleibt die Seite leer.
        </p>

        <article v-for="note in notes" :key="note.id" class="profile-note">
          <div class="post-meta">
            <span class="text-muted">{{ when(note.created_at) }}</span>
          </div>
          <MarkdownText :text="note.content" class="post-text" />
        </article>
      </div>
    </div>
  </div>
</template>
