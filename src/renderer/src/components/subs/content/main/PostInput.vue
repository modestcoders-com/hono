<script setup>
import { ref } from 'vue';
import { getDB } from '../../../../db/provider.js';
import btnActive from '../../../../assets/icons/btn_active.png';
import btnInActive from '../../../../assets/icons/btn_inactive.png';

const text = ref('');
const isActive = ref(false);

async function sendData() {
  if (!text.value.trim()) return;
  
  try {
    const db = await getDB();
    const channel = localStorage.getItem('active_channel') || 'general';
    
    // User-Daten aus DB holen
    const user = await db.getUser();
    
    await db.addPost(channel, {
      author: user?.account || localStorage.getItem('username') || 'Anonymous',
      authorHostId: user?.hostId || null,
      content: text.value,
      date: new Date().toISOString(),
      title: '',
      avatar: user?.avatar || localStorage.getItem('avatar') || '',
      url: '',
      pdf: '',
      file: ''
    });
    
    text.value = '';
    // Event auslösen, damit Chats neu lädt
    window.dispatchEvent(new CustomEvent('new-post'));
  } catch (err) {
    console.error('Failed to send post:', err);
    alert('Failed to send message: ' + err.message);
  }
}
</script>

<template>
  <div class="post-input-wrap">
    <textarea 
      type="text" 
      class="post-textarea"
      rows="1" 
      placeholder="Type your message..." 
      v-model="text" 
      @focus="isActive=true" 
      @blur="isActive=false"
      @keydown.enter.prevent="sendData"
    ></textarea>
    <button 
      type="submit" 
      class="sendButton" 
      @click="sendData()" 
      :style="{backgroundImage:`url(${isActive?btnActive:btnInActive})`}"
    ></button>
  </div>
</template>
