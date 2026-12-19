<script setup>
import { computed, onMounted, reactive, ref } from 'vue'
import Avatar from '../../../Avatar.vue'
import MarkdownText from '../../../MarkdownText.vue'
import { formatShort, t, tn } from '../../../../i18n/index.js'
import { compressImage, imageMarkdown } from '../../../../lib/image.js'
import { errorText } from '../../../../services/api.js'
import {
  avatarFor,
  fail,
  loadPersonal,
  markVisited,
  notify,
  openView,
  postComment,
  postPersonal,
  publishProfile,
  saveProfile,
  selectChannel,
  session,
} from '../../../../stores/session.js'

// ---------------------------------------------------------------- Profil

const editing = ref(false)
const saving = ref(false)
const draft = reactive({ alias: '', mail: '', avatar: '' })

function startEdit() {
  draft.alias = session.profile.alias || ''
  draft.mail = session.profile.mail || ''
  draft.avatar = session.profile.avatar || ''
  editing.value = true
}

function cancelEdit() {
  editing.value = false
}

function changeAvatar(event) {
  const file = event.target.files?.[0]
  if (!file) return

  const reader = new FileReader()
  reader.onload = e => {
    const image = new Image()
    image.onload = () => {
      const canvas = document.createElement('canvas')
      const context = canvas.getContext('2d')
      const max = 128
      let { width, height } = image

      if (width > height && width > max) {
        height *= max / width
        width = max
      } else if (height > max) {
        width *= max / height
        height = max
      }

      canvas.width = width
      canvas.height = height
      context.drawImage(image, 0, 0, width, height)
      draft.avatar = canvas.toDataURL(file.type)
    }
    image.src = e.target.result
  }
  reader.readAsDataURL(file)
}

function clearAvatar() {
  draft.avatar = ''
}

async function saveProfileData() {
  saving.value = true
  try {
    await saveProfile({ ...draft })
    editing.value = false
    // Der Steckbrief geht an die Relais, damit andere Name und Bild sehen.
    if (session.nostr.hasIdentity) {
      await publishProfile()
    } else {
      notify(t('profile.saved'))
    }
  } catch (error) {
    fail(errorText(error))
  } finally {
    saving.value = false
  }
}

// ---------------------------------------------------------------- Neues aus Gruppen

const newsOpen = ref(false)

async function markSeen() {
  await markVisited()
  newsOpen.value = false
}

async function openNews(channelId) {
  await selectChannel(channelId)
  await openView('groups')
}

// ---------------------------------------------------------------- Eigene Beiträge

const text = ref('')
const sending = ref(false)
const homeTextarea = ref(null)
const homeImageInput = ref(null)
const processingImage = ref(false)

const ownPosts = computed(() => {
  const list = session.personalPosts || []
  const children = new Map()
  const roots = []
  for (const post of list) {
    if (post.in_reply_to) {
      if (!children.has(post.in_reply_to)) children.set(post.in_reply_to, [])
      children.get(post.in_reply_to).push(post)
    } else {
      roots.push(post)
    }
  }
  roots.sort((a, b) => b.id - a.id)

  const collect = (parent, depth, out) => {
    const kids = (children.get(parent.message_id) || []).slice().sort((a, b) => a.id - b.id)
    for (const kid of kids) {
      out.push({ post: kid, depth })
      if (kid.message_id) collect(kid, depth + 1, out)
    }
  }

  return roots.map(post => {
    const comments = []
    if (post.message_id) collect(post, 0, comments)
    return { post, comments }
  })
})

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

function pickHomeImage() {
  homeImageInput.value?.click()
}

async function onHomeImageFile(event) {
  const file = event.target.files?.[0]
  event.target.value = ''
  if (!file) return
  processingImage.value = true
  try {
    const { dataUrl } = await compressImage(file)
    const snippet = imageMarkdown(dataUrl)
    const el = homeTextarea.value
    const start = el?.selectionStart ?? text.value.length
    const end = el?.selectionEnd ?? text.value.length
    const before = text.value.slice(0, start)
    const after = text.value.slice(end)
    const lead = before && !before.endsWith('\n') ? '\n' : ''
    const trail = after && !after.startsWith('\n') ? '\n' : ''
    text.value = before + lead + snippet + trail + after
  } catch (error) {
    fail(error?.message || String(error))
  } finally {
    processingImage.value = false
  }
}

// Kommentare: je Wurzelbeitrag ein Eingabefeld und optional ein Antwortziel.
const commentText = reactive({})
const replyTargets = reactive({})

function replyTo(root, comment) {
  replyTargets[root.id] = comment
}

function clearReply(root) {
  delete replyTargets[root.id]
}

async function sendComment(root) {
  const body = (commentText[root.id] || '').trim()
  if (!body) return
  const target = replyTargets[root.id] || root
  const ok = await postComment(target.id, body)
  if (ok) {
    commentText[root.id] = ''
    delete replyTargets[root.id]
  }
}

function commentKey(root) {
  return `comment-${root.id}`
}

function onCommentEnter(event, root) {
  if (event.shiftKey) return
  event.preventDefault()
  sendComment(root)
}

onMounted(loadPersonal)
</script>

<template>
  <div class="content-wrap">
    <div class="content-scroll">
      <div class="home-page">
        <!-- Eigene Seite: Profilkopf -->
        <section class="profile-header" :class="{ editing }">
          <div class="profile-header-avatar">
            <label v-if="editing" class="profile-avatar-edit" for="profile-avatar-file">
              <Avatar :src="draft.avatar" :size="96" :alt="t('profile.avatarAlt')" />
              <span class="profile-avatar-overlay">{{ t('profile.chooseImage') }}</span>
            </label>
            <Avatar v-else :src="session.profile.avatar" :size="96" :alt="t('home.ownAvatarAlt')" />
            <input
              v-if="editing"
              id="profile-avatar-file"
              type="file"
              accept="image/*"
              class="hidden-file"
              @change="changeAvatar"
            />
          </div>

          <div class="profile-header-text">
            <template v-if="editing">
              <input
                v-model="draft.alias"
                class="form-control"
                type="text"
                :placeholder="t('profile.aliasPlaceholder')"
              />
              <input
                v-model="draft.mail"
                class="form-control"
                type="email"
                :placeholder="t('profile.mailPlaceholder')"
              />
              <button
                v-if="draft.avatar"
                type="button"
                class="profile-avatar-remove"
                @click="clearAvatar"
              >
                {{ t('profile.removeAvatar') }}
              </button>
            </template>
            <template v-else>
              <strong>{{ session.profile.alias || t('home.noProfile') }}</strong>
              <p>{{ session.profile.mail || t('home.noMail') }}</p>
            </template>
          </div>

          <div class="profile-header-actions">
            <template v-if="editing">
              <button
                type="button"
                class="btn btn-primary btn-mini"
                :disabled="saving"
                @click="saveProfileData"
              >
                {{ t('profile.save') }}
              </button>
              <button type="button" class="btn btn-default btn-mini" :disabled="saving" @click="cancelEdit">
                {{ t('home.cancel') }}
              </button>
            </template>
            <button
              v-else
              type="button"
              class="profile-edit-btn"
              :title="t('home.editProfile')"
              :aria-label="t('home.editProfile')"
              @click="startEdit"
            >
              <span class="icon icon-pencil" /> {{ t('home.editProfile') }}
            </button>
          </div>
        </section>

        <!-- Neues aus den Gruppen: nur ein schmaler Streifen, wenn es etwas gibt -->
        <section v-if="session.news.length" class="news-strip">
          <div class="news-strip-head">
            <button type="button" class="news-strip-toggle" @click="newsOpen = !newsOpen">
              <span class="icon icon-newspaper" />
              <strong>{{ t('home.newsTitle') }}</strong>
              <span class="text-muted">{{ tn('home.newsCount', session.news.length) }}</span>
              <span class="news-strip-caret">{{ newsOpen ? '▾' : '▸' }}</span>
            </button>
            <button
              type="button"
              class="btn btn-default btn-mini"
              :title="t('home.markRead')"
              @click="markSeen"
            >
              <span class="icon icon-check" /> {{ t('home.read') }}
            </button>
          </div>
          <div v-if="newsOpen" class="news-list">
            <article
              v-for="item in session.news"
              :key="item.id"
              class="news-item"
              @click="openNews(item.channel_id)"
            >
              <div class="news-meta">
                <span class="news-group">{{ item.channel_display || item.channel_name }}</span>
                <strong>{{ item.author }}</strong>
                <span class="text-muted">{{ formatShort(item.date) }}</span>
              </div>
              <MarkdownText :text="item.body" class="news-body" />
            </article>
          </div>
        </section>

        <!-- Composer -->
        <section class="home-composer">
          <div v-if="session.transport !== 'nostr'" class="empty-state pad">
            <strong>{{ t('home.noNostrTitle') }}</strong>
            <p>{{ t('home.noNostrText') }}</p>
          </div>
          <template v-else>
            <button
              type="button"
              class="home-composer-image"
              :title="t('input.image')"
              :disabled="!session.nostr.hasIdentity || sending || processingImage"
              @click="pickHomeImage"
            >
              <span class="icon icon-picture" />
            </button>
            <input
              ref="homeImageInput"
              type="file"
              accept="image/*"
              class="hidden-file"
              @change="onHomeImageFile"
            />
            <textarea
              ref="homeTextarea"
              v-model="text"
              rows="3"
              :placeholder="t('home.placeholder')"
              :disabled="!session.nostr.hasIdentity || sending"
              @keydown.enter="onEnter"
            />
            <button
              type="button"
              class="btn btn-primary home-composer-send"
              :disabled="!text.trim() || sending || !session.nostr.hasIdentity"
              :title="t('input.send')"
              @click="send"
            >
              <span class="icon icon-paper-plane" />
            </button>
          </template>
        </section>
        <p v-if="session.transport === 'nostr' && !session.nostr.hasIdentity" class="group-hint home-hint">
          {{ t('home.needsIdentity') }}
        </p>

        <!-- Eigene Beiträge mit Kommentaren -->
        <section class="home-posts">
          <div v-if="!ownPosts.length" class="chats-empty">
            <p class="icon icon-newspaper big-icon" />
            <strong>{{ t('home.ownEmptyTitle') }}</strong>
            <p>{{ t('home.ownEmptyText') }}</p>
          </div>

          <article v-for="entry in ownPosts" :key="entry.post.id" class="home-post">
            <div class="post-entry post-own home-post-main">
              <Avatar :src="session.profile.avatar" :size="40" :alt="t('home.ownAvatarAlt')" class="post-avatar" />
              <div class="post-body">
                <div class="post-meta">
                  <strong>{{ entry.post.author || session.profile.alias || t('home.noProfile') }}</strong>
                  <span class="post-date">{{ formatShort(entry.post.date || entry.post.created_at) }}</span>
                </div>
                <MarkdownText v-if="entry.post.body" :text="entry.post.body" class="post-text" />
              </div>
            </div>

            <div v-if="entry.comments.length" class="comment-list">
              <div
                v-for="item in entry.comments"
                :key="item.post.id"
                class="comment-item"
                :style="{ marginLeft: item.depth * 22 + 'px' }"
              >
                <Avatar
                  :src="avatarFor(item.post.author_address, item.post.is_own)"
                  :size="28"
                  :alt="item.post.author"
                />
                <div class="comment-body">
                  <div class="post-meta">
                    <strong>{{ item.post.author || t('chats.unknown') }}</strong>
                    <span class="post-date">{{ formatShort(item.post.date || item.post.created_at) }}</span>
                    <button type="button" class="comment-reply-btn" @click="replyTo(entry.post, item.post)">
                      {{ t('home.reply') }}
                    </button>
                  </div>
                  <MarkdownText v-if="item.post.body" :text="item.post.body" class="post-text" />
                </div>
              </div>
            </div>

            <div v-if="session.transport === 'nostr' && session.nostr.hasIdentity" class="comment-box">
              <div v-if="replyTargets[entry.post.id]" class="comment-reply-banner">
                <span>{{ t('home.replyTo', { name: replyTargets[entry.post.id].author || t('chats.unknown') }) }}</span>
                <button type="button" class="icon icon-cancel" :title="t('input.discardReply')" @click="clearReply(entry.post)" />
              </div>
              <textarea
                :id="commentKey(entry.post)"
                v-model="commentText[entry.post.id]"
                rows="1"
                :placeholder="t('home.commentPlaceholder')"
                @keydown.enter="onCommentEnter($event, entry.post)"
              />
              <button
                type="button"
                class="btn btn-primary btn-mini"
                :disabled="!(commentText[entry.post.id] || '').trim()"
                @click="sendComment(entry.post)"
              >
                <span class="icon icon-paper-plane" />
              </button>
            </div>
          </article>
        </section>
      </div>
    </div>
  </div>
</template>
