<script setup>
import Avatar from '../../../Avatar.vue'
import MarkdownText from '../../../MarkdownText.vue'
import { onMounted, ref, watch } from 'vue'
import {
  activeChannel,
  loadForeignReactions,
  loadPosts,
  loadProfiles,
  openView,
  react,
  reactionsFor,
  session,
  setReplyTo,
  sync,
  threadedPosts,
} from '../../../../stores/session.js'

const EMOJIS = ['👍', '❤️', '😂', '😮', '😢', '🎉']
const reactions = ref({})
const openPicker = ref(null)

async function collectReactions() {
  const result = {}
  for (const post of session.posts) {
    result[post.id] = await reactionsFor(post.id)
  }
  reactions.value = result
}

async function loadReactions() {
  await collectReactions()
  if (session.transport !== 'nostr') return

  // Fremde Reaktionen und Namen nachziehen; nur neu zeichnen, wenn sich etwas änderte.
  const addedReactions = await loadForeignReactions()
  const addedNames = await loadProfiles()
  if (addedReactions || addedNames) {
    await loadPosts()
    await collectReactions()
  }
}

async function toggleReaction(post, emoji) {
  await react(post.id, emoji)
  reactions.value = {
    ...reactions.value,
    [post.id]: await reactionsFor(post.id),
  }
}

function showPicker(post) {
  openPicker.value = openPicker.value === post.id ? null : post.id
}

onMounted(loadReactions)
watch(() => session.posts.map(p => p.id).join(','), loadReactions)

function dateLabel(value) {
  if (!value) return ''
  const parsed = new Date(value)
  if (Number.isNaN(parsed.getTime())) return value
  return parsed.toLocaleString('de-DE', {
    day: '2-digit',
    month: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  })
}

function reply(post) {
  setReplyTo(post)
}
</script>

<template>
  <div class="chats">
    <div class="chats-header">
      <div class="chats-title">
        <strong>{{ activeChannel ? activeChannel.display_name : 'Keine Gruppe' }}</strong>
        <span v-if="activeChannel" class="text-muted">{{ activeChannel.name }}</span>
      </div>
      <div class="chats-actions">
        <span v-if="session.posts.length" class="text-muted post-count">
          {{ session.posts.length }} Beiträge
        </span>
        <button
          class="btn btn-default btn-mini"
          :disabled="session.busy || !activeChannel"
          title="Neue Beiträge laden"
          @click="sync()"
        >
          <span class="icon icon-arrows-ccw" />
          {{ activeChannel && activeChannel.transport === 'nostr' ? 'Abos erneuern' : 'Synchronisieren' }}
        </button>
      </div>
    </div>

    <div v-if="!activeChannel" class="chats-empty">
      <p class="icon icon-chat big-icon" />
      <strong>Keine Gruppe ausgewählt</strong>
      <p>Abonniere im Gruppen-Menü eine Newsgroup, um Beiträge zu sehen.</p>
      <button class="btn btn-primary" @click="openView('groups')">
        <span class="icon icon-plus" /> Gruppe wählen
      </button>
    </div>

    <div v-else-if="!session.posts.length" class="chats-empty">
      <p class="icon icon-newspaper big-icon" />
      <strong>Noch keine Beiträge gespeichert</strong>
      <p v-if="activeChannel.transport === 'nostr'">
        Die Relais liefern nur, was sie gespeichert haben. Neue Beiträge treffen
        automatisch ein, sobald jemand in dieser Gruppe schreibt.
      </p>
      <p v-else>
        Diese Gruppe liegt lokal noch nicht vor. Mit „Synchronisieren“ werden die
        neuesten Artikel vom Server geladen.
      </p>
      <button class="btn btn-primary" :disabled="session.busy" @click="sync()">
        <span class="icon icon-arrows-ccw" />
        {{ activeChannel.transport === 'nostr' ? 'Abos erneuern' : 'Jetzt synchronisieren' }}
      </button>
    </div>

    <div v-else class="chats-feed">
      <article
        v-for="{ post, depth, parent } in threadedPosts"
        :key="post.id"
        class="post-entry"
        :class="{ 'post-own': post.is_own, 'post-reply': depth > 0 }"
        :style="{ marginLeft: depth * 18 + 'px' }"
      >
        <Avatar
          :src="post.is_own ? session.profile.avatar : ''"
          :size="40"
          :alt="post.author || 'Beitrag'"
          class="post-avatar"
        />
        <div class="post-body">
          <div class="post-meta">
            <strong>{{ post.author || 'Unbekannt' }}</strong>
            <span
              v-if="post.author_address && !post.author_address.startsWith(post.author)"
              class="text-muted"
            >{{ post.author_address }}</span>
            <span class="post-date">{{ dateLabel(post.date) }}</span>
            <span v-if="post.article_number" class="post-number">#{{ post.article_number }}</span>
          </div>

          <div v-if="parent" class="post-parent">
            <span class="icon icon-reply" /> Antwort auf „{{ parent.subject || parent.author }}“
          </div>

          <h6 v-if="post.subject && !post.subject.startsWith('Re:')" class="post-subject">
            {{ post.subject }}
          </h6>

          <MarkdownText v-if="post.body" :text="post.body" class="post-text" />
          <p v-else class="post-text text-muted">(nur Kopfzeilen geladen)</p>

          <div class="post-actions">
            <button class="btn btn-mini" @click="reply(post)">
              <span class="icon icon-reply" /> Antworten
            </button>
            <button
              v-if="session.transport === 'nostr'"
              class="btn btn-mini"
              title="Reagieren"
              @click="showPicker(post)"
            >
              <span class="icon icon-heart-empty" /> Reagieren
            </button>
          </div>

          <div v-if="openPicker === post.id && session.transport === 'nostr'" class="emoji-picker">
            <button
              v-for="emoji in EMOJIS"
              :key="emoji"
              class="emoji-choice"
              @click="toggleReaction(post, emoji)"
            >
              {{ emoji }}
            </button>
          </div>

          <div v-if="(reactions[post.id] || []).length" class="reaction-row">
            <button
              v-for="entry in reactions[post.id]"
              :key="entry.emoji"
              class="reaction-chip"
              :class="{ mine: entry.mine }"
              @click="toggleReaction(post, entry.emoji)"
            >
              {{ entry.emoji }} {{ entry.count }}
            </button>
          </div>
        </div>
      </article>
    </div>
  </div>
</template>
