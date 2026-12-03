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

  // user accent overrides the theme one; text on it goes dark or light by luminance
  watchEffect(() => {
    const style = document.documentElement.style;
    const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(
      AppConfig().accentColor,
    );
    if (!m) {
      style.removeProperty("--c-accent");
      style.removeProperty("--c-accent-fg");
      return;
    }
    const [r, g, b] = m.slice(1).map((h) => parseInt(h, 16));
    style.setProperty("--c-accent", `${r} ${g} ${b}`);
    style.setProperty(
      "--c-accent-fg",
      0.299 * r + 0.587 * g + 0.114 * b > 150 ? "17 17 17" : "255 255 255",
    );
  });

  const app = createApp(App);
  app.use(i18nPlugin);
  app.mount("#app");
  if (import.meta.env.DEV) {
    app.config.performance = true;
    console.error("DEV MODE");
  }
})();
