<template>
  <div class="p-3 flex flex-col h-full items-center">
    <div class="flex flex-col items-center p-4 mb-4">
      <div class="glass-card w-20 h-20 flex items-center justify-center mb-4">
        <img class="w-12 h-12" src="/images/jeweler.png" />
      </div>
      <p class="text-xl font-semibold text-gradient">Exiled Exchange Reborn</p>
      <p class="text-gray-500 mt-1">{{ t("app.version", [version]) }}</p>
      <div class="flex gap-3 mt-2 text-gray-400">
        <a
          class="hover:text-accent"
          href="https://github.com/Kvan7/exiled-exchange-2/releases"
          target="_blank"
          >{{ t("app.release_notes") }}</a
        >
        <a
          class="hover:text-accent"
          href="https://github.com/Kvan7/exiled-exchange-2/issues"
          target="_blank"
          >{{ t("app.report_bug") }}</a
        >
      </div>
    </div>
    <div class="glass-card p-4 whitespace-nowrap min-w-min w-80">
      <p class="font-semibold text-gray-200">{{ info.str1 }}</p>
      <p class="text-gray-500 text-xs mt-0.5">{{ info.str2 }}</p>
      <button v-if="info.action" @click="info.action" class="btn w-full mt-3">
        {{ info.actionText }}
      </button>
    </div>
  </div>
</template>

<script lang="ts">
import { defineComponent, computed } from "vue";
import { useI18n } from "vue-i18n";
import { Host } from "@/web/background/IPC";
import { DateTime } from "luxon";

function checkForUpdates() {
  Host.sendEvent({
    name: "CLIENT->MAIN::user-action",
    payload: { action: "check-for-update" },
  });
}

function openDownloadPage() {
  window.open("https://github.com/Kvan7/exiled-exchange-2/releases");
}

function quitAndInstall() {
  Host.sendEvent({
    name: "CLIENT->MAIN::user-action",
    payload: { action: "update-and-restart" },
  });
}

function fmtTime(millis: number) {
  return DateTime.fromMillis(millis).toRelative({ style: "long" }) ?? "n/a";
}

export default defineComponent({
  name: "settings.about",
  inheritAttrs: false,
  setup() {
    const { t } = useI18n();

    const info = computed(() => {
      const rawInfo = Host.updateInfo.value;
      switch (rawInfo.state) {
        case "initial":
          return {
            str1: t("updates.maybe_outdated"),
            str2: t("updates.never_checked"),
            action: checkForUpdates,
            actionText: t("updates.check_now"),
          };
        case "checking-for-update":
          return { str1: t("updates.checking"), str2: t("please_wait") };
        case "update-not-available":
          return {
            str1: t("updates.latest"),
            str2: t("updates.last_checked", [fmtTime(rawInfo.checkedAt)]),
            action: checkForUpdates,
            actionText: t("updates.check_now"),
          };
        case "error":
          return {
            str1: t("updates.maybe_outdated"),
            str2: t("updates.error"),
            action: openDownloadPage,
            actionText: t("updates.downloads_page"),
          };
        case "update-downloaded":
          return {
            str1: t("updates.available", [rawInfo.version]),
            str2: t("updates.installed_on_exit"),
            action: quitAndInstall,
            actionText: t("updates.install_now"),
          };
        case "update-available":
          return rawInfo.noDownloadReason
            ? {
                str1: t("updates.available", [rawInfo.version]),
                str2:
                  rawInfo.noDownloadReason === "not-supported"
                    ? t("updates.download_manually")
                    : t("updates.download_disabled"),
                action: openDownloadPage,
                actionText: t("updates.downloads_page"),
              }
            : {
                str1: t("updates.available", [rawInfo.version]),
                str2: t("updates.downloading"),
              };
      }
    });

    return {
      t,
      info,
      version: Host.version,
    };
  },
});
</script>
