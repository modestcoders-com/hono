<script setup>
import Avatar from '../../../Avatar.vue'
import MarkdownText from '../../../MarkdownText.vue'
import { onMounted, ref, watch } from 'vue'
import { formatShort, t, tn } from '../../../../i18n/index.js'
import {
  activeChannel,
  avatarFor,
  loadForeignReactions,
  loadPosts,
  loadProfiles,
  openDm,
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
  openPicker.value = null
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

function reply(post) {
  setReplyTo(post)
}

function startDm(post) {
  openDm(post.author_address, post.author)
}
</script>

<template>
  <div class="chats">
    <div class="chats-header">
      <div class="chats-title">
        <strong>{{ activeChannel ? activeChannel.display_name : t('chats.noGroup') }}</strong>
        <span v-if="activeChannel" class="text-muted">
          {{ activeChannel.scope === 'dm' ? t('contacts.chatHint') : activeChannel.name }}
        </span>
      </div>
      <div class="chats-actions">
        <span v-if="session.posts.length" class="text-muted post-count">
          {{ tn('chats.posts', session.posts.length) }}
        </span>
        <button
          v-if="activeChannel && activeChannel.scope === 'group'"
          class="btn btn-default btn-mini"
          :disabled="session.busy || !activeChannel"
          :title="t('chats.syncHint')"
          @click="sync()"
        >
          <span class="icon icon-arrows-ccw" />
          {{ activeChannel && activeChannel.transport === 'nostr' ? t('chats.renew') : t('chats.sync') }}
        </button>
      </div>
    </div>

    <div v-if="!activeChannel" class="chats-empty">
      <p class="icon icon-chat big-icon" />
      <strong>{{ t('chats.noChannelTitle') }}</strong>
      <p>{{ t('chats.noChannelText') }}</p>
      <button class="btn btn-primary" @click="openView('groups')">
        <span class="icon icon-plus" /> {{ t('chats.pickGroup') }}
      </button>
    </div>

    <div v-else-if="!session.posts.length" class="chats-empty">
      <p class="icon icon-newspaper big-icon" />
      <strong>{{ t('chats.noPostsTitle') }}</strong>
      <p v-if="activeChannel.scope === 'dm'">{{ t('chats.noPostsDm') }}</p>
      <p v-else-if="activeChannel.transport === 'nostr'">{{ t('chats.noPostsNostr') }}</p>
      <p v-else>{{ t('chats.noPostsUsenet') }}</p>
      <button
        v-if="activeChannel.scope === 'group'"
        class="btn btn-primary"
        :disabled="session.busy"
        @click="sync()"
      >
        <span class="icon icon-arrows-ccw" />
        {{ activeChannel.transport === 'nostr' ? t('chats.renew') : t('chats.renewNow') }}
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
          :src="avatarFor(post.author_address, post.is_own)"
          :size="40"
          :alt="post.author || t('chats.authorAlt')"
          class="post-avatar"
        />
        <div class="post-body">
          <div class="post-meta">
            <strong>{{ post.author || t('chats.unknown') }}</strong>
            <span
              v-if="
                activeChannel?.scope !== 'dm' &&
                post.author_address &&
                !post.author_address.startsWith(post.author)
              "
              class="text-muted"
            >{{ post.author_address }}</span>
            <span class="post-date">{{ formatShort(post.date) }}</span>
            <span v-if="post.article_number" class="post-number">#{{ post.article_number }}</span>
            <button
              v-if="
                session.transport === 'nostr' &&
                activeChannel?.scope !== 'dm' &&
                !post.is_own &&
                post.author_address &&
                post.author_address.length === 64
              "
              class="post-dm"
              :title="t('chats.sendDm')"
              @click="startDm(post)"
            >
              <span class="icon icon-mail" />
            </button>
          </div>

          <div v-if="parent" class="post-parent">
            <span class="icon icon-reply" />
            {{ t('chats.answerTo', { subject: parent.subject || parent.author }) }}
          </div>

          <h6 v-if="post.subject && !post.subject.startsWith('Re:')" class="post-subject">
            {{ post.subject }}
          </h6>

          <MarkdownText v-if="post.body" :text="post.body" class="post-text" />
          <p v-else class="post-text text-muted">{{ t('chats.headersOnly') }}</p>

          <div class="post-actions">
            <button
              v-if="activeChannel?.scope !== 'dm'"
              class="btn btn-mini"
              @click="reply(post)"
            >
              <span class="icon icon-reply" /> {{ t('chats.reply') }}
            </button>
            <button
              v-if="session.transport === 'nostr'"
              class="post-more"
              :class="{ active: openPicker === post.id }"
              :title="t('chats.react')"
              :aria-label="t('chats.react')"
              @click="showPicker(post)"
            >…</button>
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
