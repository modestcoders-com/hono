<script setup>
import { computed, onMounted, ref, watch } from 'vue'
import Avatar from '../../../Avatar.vue'
import MarkdownText from '../../../MarkdownText.vue'
import { errorText, invoke } from '../../../../services/api.js'
import { formatDate, t } from '../../../../i18n/index.js'
import { fail, openDm, session } from '../../../../stores/session.js'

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
    error.value = t('contacts.notNostr')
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
  return formatDate(new Date(value * 1000), {
    day: '2-digit',
    month: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })
}

async function writeMessage() {
  if (!contact.value) return
  await openDm(contact.value.address, contact.value.name || null)
}
</script>

<template>
  <div class="content-wrap">
    <div class="content-scroll">
      <div v-if="!contact" class="chats-empty">
        <p class="icon icon-users big-icon" />
        <strong>{{ t('contacts.noSelection') }}</strong>
        <p>{{ t('contacts.noSelectionText') }}</p>
      </div>

      <div v-else class="profile-page">
        <div class="profile-cover">
          <Avatar :src="contact.avatar" :size="96" :alt="contact.name || contact.address" />
          <div class="profile-identity">
            <strong>{{ contact.name || contact.address.slice(0, 12) }}</strong>
            <code class="identity-value">{{ contact.address }}</code>
          </div>
          <button
            v-if="!isSelf && session.transport === 'nostr'"
            type="button"
            class="btn btn-primary btn-mini profile-message-btn"
            @click="writeMessage"
          >
            <span class="icon icon-mail" /> {{ t('contacts.writeMessage') }}
          </button>
        </div>

        <p v-if="isSelf" class="profile-hint">{{ t('contacts.ownPage') }}</p>

        <h4 class="profile-section">{{ t('contacts.posts') }}</h4>

        <p v-if="loading" class="text-muted">{{ t('contacts.loading') }}</p>
        <p v-else-if="error" class="group-hint error">{{ error }}</p>
        <p v-else-if="!notes.length" class="text-muted">{{ t('contacts.noneFound') }}</p>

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
