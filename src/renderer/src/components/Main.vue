<script setup>
import Sidebar from './subs/content/Sidebar.vue'
import Menubar from './subs/content/Menubar.vue'
import Content from './subs/content/Content.vue'
</script>

<template>
  <div class="window">
    <div class="window-content">
      <div class="pane-xs menubar">
        <Menubar />
      </div>
      <div class="pane-group">
        <div class="pane-sm sidebar">
          <Sidebar />
        </div>
        <div class="pane">
          <Content />
        </div>
      </div>
    </div>
  </div>
</template>
