<script setup>
import Chats from './main/Chats.vue';
import PostInput from './main/PostInput.vue';

const emit = defineEmits(['contactClick']);

function onContactClick(contact) {
  emit('contactClick', contact);
}
</script>

<template>
  <div class="content-wrap d-flex flex-column h-100">
    <div class="flex-grow-1 overflow-auto">
      <Chats @contactClick="onContactClick" />
    </div>
    <PostInput />
  </div>
</template>
