<script setup lang="ts">
// import { reactive } from "vue";

// const playState = reactive({
//   isPlaying: false,
// });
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
.container {
  width: 100vw;
  height: 100vh;
  overflow: hidden;
}

.player-container {
  width: 100%;
  height: 100%;
  box-sizing: border-box;
  border: 1px solid #fff;
}

.player {
  display: block;
  width: 100%;
  height: 100%;
}
</style>
