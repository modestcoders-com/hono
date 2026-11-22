<script setup>
import { ref } from 'vue'
import Avatar from '../../../Avatar.vue'
import MarkdownText from '../../../MarkdownText.vue'
import { formatDate, t } from '../../../../i18n/index.js'
import { postPersonal, session } from '../../../../stores/session.js'
// import { Profile } from './Profile.vue'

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

    <section class="quickprofile">
      <div class="profile-avatar-item">
        <Avatar :src="session.profile.avatar" size="48px" :alt="t('home.ownAvatarAlt')" />
      </div>
      <div class="profile-fields">
        <strong>{{ session.profile.alias || t('home.noProfile') }}</strong>
        <p v-if="session.profile.mail">{{ session.profile.mail }}</p>
        <p v-else class="muted">{{ t('home.noMail') }}</p>
      </div>
    </section>

    <section class="quickposts">
      <div class="side-heading">
        {{ session.transport === 'nostr' ? t('home.lastOwn') : t('home.hint') }}
      </div>
      <div class="container quickmessages">
        <div v-if="session.transport !== 'nostr'" class="empty-state pad">
          <strong>{{ t('home.noNostrTitle') }}</strong>
          <p>{{ t('home.noNostrText') }}</p>
        </div>
        <ul v-if="session.transport === 'nostr'" class="list-group">
          <li v-for="post in session.personalPosts.slice(0, 6)" :key="post.id" class="own-post">
            <small class="text-muted">{{ formatDate(post.date || post.created_at) }}</small>
            <MarkdownText :text="post.body" class="own-post-text" />
          </li>
          <li v-if="!session.personalPosts.length" class="list-group-item empty-state">
            <div class="media-body">
              <strong>{{ t('home.ownEmptyTitle') }}</strong>
              <p>{{ t('home.ownEmptyText') }}</p>
            </div>
          </li>
        </ul>
      </div>
    </section>

    <section class="quickinput">
      <div v-if="session.transport === 'nostr'" class="side-heading">{{ t('home.newPost') }}</div>
      <div v-if="session.transport === 'nostr'" class="quickinput-group">
        <textarea
        v-model="text"
        rows="3"
        :placeholder="t('home.placeholder')"
        :disabled="!session.nostr.hasIdentity || sending"
        @keydown.enter="onEnter"
        />
        <button
        class="btn btn-primary"
        :disabled="!text.trim() || sending || !session.nostr.hasIdentity"
        @click="send"
        >
        <span class="icon icon-paper-plane" />
      </button>
      </div>
      <p v-if="!session.nostr.hasIdentity" class="group-hint">
        {{ t('home.needsIdentity') }}
      </p>
    </section>
  </div>
</template>
