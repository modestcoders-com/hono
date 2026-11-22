<script setup>
import MarkdownText from '../../../MarkdownText.vue'
import { formatShort, t, tn } from '../../../../i18n/index.js'
import {
  markVisited,
  openView,
  selectChannel,
  session,
} from '../../../../stores/session.js'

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
            <strong>{{ t('home.newsTitle') }}</strong>
            <span v-if="session.news.length" class="text-muted">
              {{ tn('home.newsCount', session.news.length) }}
            </span>
          </div>
          <div class="chats-actions">
            <button
              v-if="session.news.length"
              class="btn btn-default btn-mini"
              :title="t('home.markRead')"
              @click="markSeen"
            >
              <span class="icon icon-check" /> {{ t('home.read') }}
            </button>
          </div>
        </div>

        <div v-if="!session.news.length" class="chats-empty">
          <p class="icon icon-newspaper big-icon" />
          <strong>{{ t('home.nothingNew') }}</strong>
          <p>{{ t('home.nothingNewText') }}</p>
          <button class="btn btn-primary" @click="openView('groups')">
            <span class="icon icon-chat" /> {{ t('home.toGroups') }}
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
              <span class="text-muted">{{ formatShort(item.date) }}</span>
            </div>
            <MarkdownText :text="item.body" class="news-body" />
          </article>
        </div>
      </div>
    </div>
  </div>
</template>
