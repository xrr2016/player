import naive from "naive-ui";
import { createApp } from "vue";
import Root from "./Root.vue";

const app = createApp(Root);
app.use(naive);
app.mount("#app");
