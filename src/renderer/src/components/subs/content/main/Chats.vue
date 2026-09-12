<script setup>
import { ref, watch, onMounted, onUnmounted } from 'vue';
import { getDB } from '../../../../db/provider.js';

const props = defineProps({
  selected: { type: String, default: '' }
});

const emit = defineEmits(['noPass', 'contactClick']);

const posts = ref([]);
const reply = ref({});

async function getPosts() {
  try {
    const db = await getDB();
    const channel = localStorage.getItem('active_channel') || 'general';
    const result = await db.getPosts(channel);
    
    posts.value = result.map(post => ({
      ident: post.id,
      channel: post.channel,
      date: post.date,
      author: post.author,
      authorHostId: post.authorHostId,
      avatar: post.avatar,
      heading: post.title,
      content: post.content,
      url: post.purl,
      pdf: post.pdf,
      image: post.files,
      replied: post.replies || []
    }));
  } catch (err) {
    console.error('Failed to load posts:', err);
  }
}

function onAuthorClick(post) {
  if (post.authorHostId) {
    emit('contactClick', {
      hostId: post.authorHostId,
      name: post.author,
      avatar: post.avatar
    });
  }
}

function replying(id, channel, author) {
  reply.value = { id, channel, author };
}

function onNewPost() {
  getPosts();
}

function onChannelChanged() {
  posts.value = [];
  getPosts();
}

onMounted(() => {
  getPosts();
  window.addEventListener('new-post', onNewPost);
  window.addEventListener('channel-changed', onChannelChanged);
});

onUnmounted(() => {
  window.removeEventListener('new-post', onNewPost);
  window.removeEventListener('channel-changed', onChannelChanged);
});

watch(() => props.selected, () => {
  posts.value = [];
  getPosts();
});
</script>

<template>
  <div class="home px-5 py-2 d-flex flex-column">
    <div v-if="posts.length === 0" class="text-center text-muted py-5">
      <p>No messages yet. Start the conversation!</p>
    </div>
    <div v-else ref="Content" class="wrapper pre-scrollable d-block justify-content-center pb-4" id="content">
      <div 
        v-for="(post, index) in posts" 
        :key="index"
        class="post-entry mb-3 p-3 border rounded"
      >
        <div class="d-flex align-items-start">
          <img 
            :src="post.avatar || '../../../assets/avatar/avatar.png'" 
            class="img-circle me-3" 
            width="48" height="48"
            style="cursor: pointer;"
            @click="onAuthorClick(post)"
            :title="post.authorHostId ? 'Click to contact' : ''"
          />
          <div class="flex-grow-1">
            <strong 
              style="cursor: pointer;"
              @click="onAuthorClick(post)"
              :title="post.authorHostId ? 'Click to contact' : ''"
            >{{ post.author || 'Anonymous' }}</strong>
            <small class="text-muted ms-2">{{ post.date }}</small>
            <h6 v-if="post.heading" class="mt-1">{{ post.heading }}</h6>
            <p class="mb-1">{{ post.content }}</p>
            <div v-if="post.replied && post.replied.length" class="mt-2">
              <div v-for="(reply, rIndex) in post.replied" :key="rIndex" class="ms-3 py-1 border-start ps-2">
                <small><strong>{{ reply.author || reply.rusername }}</strong>: {{ reply.content || reply.rposttext }}</small>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
