<script setup>
import { ref } from 'vue'
import MarkdownText from '../../../MarkdownText.vue'
import { postPersonal, session } from '../../../../stores/session.js'

const text = ref('')
const sending = ref(false)

async function send() {
  if (!text.value.trim() || sending.value) return
  sending.value = true
  const body = text.value
  text.value = ''
  const ok = await postPersonal(body)
  if (!ok) text.value = body
  sending.value = false
}

function onEnter(event) {
  if (event.shiftKey) return
  event.preventDefault()
  send()
}
</script>

<template>
  <div class="home-sidebar">
    <div v-if="session.transport === 'nostr'" class="side-heading">Neuer Beitrag</div>

    <div v-if="session.transport === 'nostr'" class="personal-composer">
      <textarea
        v-model="text"
        class="personal-textarea"
        rows="3"
        placeholder="Was möchtest du teilen?"
        :disabled="!session.nostr.hasIdentity || sending"
        @keydown.enter="onEnter"
      />
      <button
        class="btn btn-primary personal-send"
        :disabled="!text.trim() || sending || !session.nostr.hasIdentity"
        @click="send"
      >
        <span class="icon icon-paper-plane" /> Posten
      </button>
      <p v-if="!session.nostr.hasIdentity" class="group-hint">
        Beiträge brauchen eine Nostr-Identität in den Einstellungen.
      </p>
    </div>

    <div class="side-heading">
      {{ session.transport === 'nostr' ? 'Letzte eigene Beiträge' : 'Hinweis' }}
    </div>

    <div v-if="session.transport !== 'nostr'" class="empty-state pad">
      <strong>Diese Seite gehört zu Nostr</strong>
      <p>Im Usenet gibt es keine persönliche Pinnwand.</p>
    </div>
    <ul v-if="session.transport === 'nostr'" class="list-group">
      <li v-for="post in session.personalPosts.slice(0, 6)" :key="post.id" class="own-post">
        <small class="text-muted">{{ new Date(post.date || post.created_at).toLocaleString('de-DE') }}</small>
        <MarkdownText :text="post.body" class="own-post-text" />
      </li>
      <li v-if="!session.personalPosts.length" class="list-group-item empty-state">
        <div class="media-body">
          <strong>Noch nichts gepostet</strong>
          <p>Deine Beiträge erscheinen hier und auf deiner Seite.</p>
        </div>
      </li>
    </ul>
  </div>
</template>
