import { createApp, watch, watchEffect } from "vue";
import App from "./web/App.vue";
import * as I18n from "./web/i18n";
import * as Data from "./assets/data";
import { initConfig, AppConfig } from "./web/Config";
import { Host } from "./web/background/IPC";
(async function () {
  await initConfig();
  const i18nPlugin = await I18n.init(AppConfig().uiLanguage);
  await Data.init(AppConfig().language);
  await Host.init();

  watch(
    () => AppConfig().language,
    async () => {
      await Data.loadForLang(AppConfig().language);
    },
  );
  watch(
    () => AppConfig().uiLanguage,
    (lang) => I18n.loadLang(lang),
  );

  // on <html> so popovers teleported to <body> get the theme too
  watchEffect(() => {
    const light = AppConfig().theme === "light";
    document.documentElement.classList.toggle("theme-light", light);
    document.documentElement.classList.toggle("theme-dark", !light);
  });

  const app = createApp(App);
  app.use(i18nPlugin);
  app.mount("#app");
  if (import.meta.env.DEV) {
    app.config.performance = true;
    console.error("DEV MODE");
  }
})();
