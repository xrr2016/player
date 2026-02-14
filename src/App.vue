<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { reactive } from "vue";

async function api() {
  const data = await invoke("api");
  console.log("api:data:", data);
}

const playState = reactive({
  isPlaying: false,
});
</script>

<template>
  <main class="container">
    <!-- <n-space>
      <n-button>Default</n-button>
      <n-button type="tertiary"> Tertiary </n-button>
      <n-button type="primary"> Primary </n-button>
      <n-button type="info"> Info </n-button>
      <n-button type="success"> Success </n-button>
      <n-button type="warning"> Warning </n-button>
      <n-button type="error"> Error </n-button>
    </n-space> -->

    <div class="player-container">
      <iframe
        class="player"
        src="//player.bilibili.com/player.html?isOutside=true&aid=115920043315272&bvid=BV1zKkaBoEa8&cid=35477325106&p=2"
        scrolling="no"
        border="0"
        frameborder="no"
        framespacing="0"
        :allowfullscreen="false"
      ></iframe>
    </div>
  </main>
</template>

<style scoped>
.player-container {
  width: 100vw;
  height: 100vh;
  box-sizing: border-box;
  border: 1px solid #fff;
}
.player {
  width: 100%;
  height: 100%;
}
</style>
