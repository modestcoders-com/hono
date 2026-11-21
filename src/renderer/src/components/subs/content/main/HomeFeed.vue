<script setup>
import MarkdownText from '../../../MarkdownText.vue'
import {
  markVisited,
  openView,
  selectChannel,
  session,
} from '../../../../stores/session.js'

function when(value) {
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

async function open(channelId) {
  await selectChannel(channelId)
  openView('groups')
}

async function markSeen() {
  await markVisited()
}
</script>

<template>
  <div class="content-wrap">
    <div class="content-scroll">
      <div class="chats">
        <div class="chats-header">
          <div class="chats-title">
            <strong>Neues seit deinem letzten Besuch</strong>
            <span v-if="session.news.length" class="text-muted">
              {{ session.news.length }} Beiträge
            </span>
          </div>
          <div class="chats-actions">
            <button
              v-if="session.news.length"
              class="btn btn-default btn-mini"
              title="Alles als gesehen markieren"
              @click="markSeen"
            >
              <span class="icon icon-check" /> Gelesen
            </button>
          </div>
        </div>

        <div v-if="!session.news.length" class="chats-empty">
          <p class="icon icon-newspaper big-icon" />
          <strong>Nichts Neues</strong>
          <p>
            Hier sammeln sich Meldungen aus deinen abonnierten Gruppen, sobald
            jemand etwas schreibt.
          </p>
          <button class="btn btn-primary" @click="openView('groups')">
            <span class="icon icon-chat" /> Zu den Gruppen
          </button>
        </div>

        <div v-else class="news-list">
          <article
            v-for="item in session.news"
            :key="item.id"
            class="news-item"
            @click="open(item.channel_id)"
          >
            <div class="news-meta">
              <span class="news-group">{{ item.channel_display || item.channel_name }}</span>
              <strong>{{ item.author }}</strong>
              <span class="text-muted">{{ when(item.date) }}</span>
            </div>
            <MarkdownText :text="item.body" class="news-body" />
          </article>
        </div>
      </div>
    </div>
  </div>
</template>
