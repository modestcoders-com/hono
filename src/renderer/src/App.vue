<script setup>
import { ref } from "vue";
import Content from "./components/Main.vue";
import Headers from "./components/Headers.vue";
import Footers from "./components/Footers.vue";

const sidebarView = ref("home");

function onSetView(view) {
  sidebarView.value = view;
}

function onContactClick(contact) {
  console.log("Contact clicked:", contact);
  // TODO: PM-Fenster öffnen oder Kontaktliste anzeigen
}
</script>

<template>
  <div data-tauri-drag-region class="custom-titlebar">
    <div>
      <button @click="showMenu" class="control-btn">
        <span class="menu-btn">㊂</span>
      </button>
    </div>
    <div class="title">hono</div>
    <div class="custom-controls">
      <button @click="minimizeWindow" class="control-btn">
        <span class="big yellow">●</span>
      </button>
      <button @click="toggleMaximize" class="control-btn">
        <span class="big green">●</span>
      </button>
      <button @click="closeWindow" class="control-btn close">
        <span class="big red">●</span>
      </button>
    </div>
  </div>
  <div class="page-content">
    <Headers @setView="onSetView" />
    <Content :activeView="sidebarView" @contactClick="onContactClick" />
    <Footers />
  </div>
</template>
