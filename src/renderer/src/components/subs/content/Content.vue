<script setup>
import HomeFeed from './main/HomeFeed.vue'
import DirectoryPage from './main/DirectoryPage.vue'
import ContactPage from './main/ContactPage.vue'
import Chats from './main/Chats.vue'
import PostInput from './main/PostInput.vue'
import Settings from './main/Settings.vue'
import { session } from '../../../stores/session.js'
</script>

<template>
  <Settings v-if="session.view === 'settings'" />
  <DirectoryPage v-else-if="session.view === 'directory'" />
  <ContactPage v-else-if="session.view === 'contacts'" />
  <HomeFeed v-else-if="session.view === 'home'" />
  <div v-else-if="session.view === 'dm'" class="content-wrap">
    <div class="content-scroll">
      <Chats />
    </div>
    <PostInput />
  </div>
  <div v-else class="content-wrap">
    <div class="content-scroll">
      <Chats />
    </div>
    <PostInput />
  </div>
</template>
