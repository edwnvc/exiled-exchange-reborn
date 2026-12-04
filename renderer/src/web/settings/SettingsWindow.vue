<template>
  <div :class="$style.backdrop">
    <div :class="$style.window" class="glass-panel ui-enter">
      <aside :class="$style.sidebar">
        <div class="flex items-center gap-2 px-1 pb-4">
          <div :class="$style.logo">
            <img src="/images/reborn.png" class="w-9 h-9" />
          </div>
          <div class="leading-tight">
            <div class="font-poe-sc text-base text-gradient">Exiled Exchange</div>
            <div class="font-poe-sc text-xs text-gray-300">Reborn</div>
          </div>
        </div>
        <nav class="flex flex-col gap-0.5 overflow-y-auto min-h-0">
          <template v-for="item of menuItems">
            <button
              v-if="item.type === 'menu-item'"
              @click="item.select"
              :class="[
                $style['menu-item'],
                { [$style['active']]: item.isSelected },
              ]"
            >
              {{ item.name }}
            </button>
            <div v-else :class="$style.separator" />
          </template>
        </nav>
        <button
          v-if="menuItems.length >= 4"
          :class="$style['quit-btn']"
          @click="quit"
        >
          <i class="fas fa-power-off mr-1.5"></i>{{ t("app.quit") }}
        </button>
      </aside>
      <main class="grow layout-column min-w-0">
        <header :class="$style.header" class="flex items-start justify-between px-7 pt-6 pb-3">
          <div>
            <div class="text-xs text-gray-500">{{ t("settings.title") }}</div>
            <h1 class="font-poe-sc text-2xl text-gradient">
              {{ sectionTitle }}
            </h1>
          </div>
          <div class="flex gap-1.5">
            <button
              class="btn-round"
              :title="isDark ? t('Light mode') : t('Dark mode')"
              @click="toggleTheme"
            >
              <i class="fas" :class="isDark ? 'fa-sun' : 'fa-moon'"></i>
            </button>
            <button class="btn-round" @click="cancel" :title="t('Close')">
              <i class="fas fa-times"></i>
            </button>
          </div>
        </header>
        <div class="grow overflow-y-auto min-h-0 px-4 text-gray-200">
          <component
            v-if="configClone"
            :is="selectedComponent"
            :config="configClone"
            :configWidget="configWidget"
          />
        </div>
        <footer class="flex justify-end gap-2 px-7 py-4">
          <button @click="cancel" class="btn">{{ t("Cancel") }}</button>
          <button @click="save" class="btn-primary">{{ t("Save") }}</button>
        </footer>
      </main>
    </div>
  </div>
</template>

<script lang="ts">
import {
  defineComponent,
  shallowRef,
  computed,
  Component,
  PropType,
  nextTick,
  inject,
  reactive,
  watch,
} from "vue";
import { useI18n } from "vue-i18n";
import {
  AppConfig,
  updateConfig,
  saveConfig,
  pushHostConfig,
  Config,
} from "@/web/Config";
import { Host } from "@/web/background/IPC";
import type {
  Widget,
  WidgetManager,
  WidgetSpec,
} from "@/web/overlay/interfaces";
import SettingsHotkeys from "./hotkeys.vue";
import SettingsChat from "./chat.vue";
import SettingsGeneral from "./general.vue";
import SettingsAbout from "./about.vue";
import SettingsPricecheck from "../price-check/settings-price-check.vue";
import SettingsItemcheck from "../item-check/settings-item-check.vue";
import SettingsHelp from "./help.vue";
import SettingsDebug from "./debug.vue";
import SettingsMaps from "../map-check/settings-maps.vue";
import SettingsStashSearch from "../stash-search/stash-search-editor.vue";
import SettingsStopwatch from "../stopwatch/settings-stopwatch.vue";
import SettingsLeveling from "../leveling/settings-leveling.vue";
import SettingsLibrary from "../library/settings-library.vue";
import { disableWidget, enableWidget, findWidget } from "./utils";

function quit() {
  Host.sendEvent({
    name: "CLIENT->MAIN::user-action",
    payload: { action: "quit" },
  });
}

// closing Settings goes back to the game, not to the overlay menu
function focusGame() {
  Host.sendEvent({ name: "OVERLAY->MAIN::focus-game", payload: undefined });
}

export default defineComponent({
  widget: {
    type: "settings",
    instances: "single",
    initInstance: () => {
      return {
        wmId: 0,
        wmType: "settings",
        wmTitle: "{icon=fa-cog}",
        wmWants: "hide",
        wmZorder: "exclusive",
        wmFlags: ["invisible-on-blur", "ignore-ui-visibility"],
      };
    },
  } satisfies WidgetSpec,
  props: {
    config: {
      type: Object as PropType<Widget>,
      required: true,
    },
  },
  setup(props) {
    const wm = inject<WidgetManager>("wm")!;
    const { t } = useI18n();

    nextTick(() => {
      props.config.wmWants = "hide";
    });

    const selectedComponent = shallowRef<Component>(SettingsHotkeys);

    const configClone = shallowRef<Config | null>(null);
    watch(
      () => props.config.wmWants,
      (wmWants) => {
        if (wmWants === "show") {
          configClone.value = reactive(JSON.parse(JSON.stringify(AppConfig())));
        } else {
          configClone.value = null;
          if (selectedWmId.value != null) {
            selectedWmId.value = null;
            selectedComponent.value = SettingsHotkeys;
          }
        }
      },
    );

    const selectedWmId = shallowRef<number | null>(null);
    const configWidget = computed(() =>
      configClone.value?.widgets.find((w) => w.wmId === selectedWmId.value),
    );

    watch(
      () => props.config.wmFlags,
      (wmFlags) => {
        const flagStr = wmFlags.find((flag) =>
          flag.startsWith("settings::widget="),
        );
        if (flagStr) {
          const _wmId = Number(flagStr.split("=")[1]);
          const _widget = wm.widgets.value.find((w) => w.wmId === _wmId)!;
          selectedWmId.value = _wmId;
          selectedComponent.value = menuByType(_widget.wmType)[0][0];
          wm.setFlag(props.config.wmId, flagStr, false);
        }
      },
      { deep: true },
    );

    watch(
      // any widget that requires client log
      () => configClone.value?.readClientLog,
      (curr, prev) => {
        if (curr === prev || curr === undefined) return;
        const xpTracker = findWidget("experience-tracker", configClone.value!);
        if (curr) {
          // Show widgets requiring this setting
          if (xpTracker) {
            enableWidget(xpTracker);
          }
        } else {
          // Hide widgets requiring this setting
          if (xpTracker) {
            disableWidget(xpTracker);
          }
        }
      },
    );

    watch(
      () =>
        configClone.value?.enableAlphas &&
        configClone.value?.alphas.includes("library"),
      (curr) => {
        if (curr === undefined) return;
        const library = findWidget("library", configClone.value!);
        if (!library) return;

        if (curr) {
          enableWidget(library);
        } else {
          disableWidget(library);
        }
      },
    );

    const menuItems = computed(() =>
      flatJoin(
        menuByType(configWidget.value?.wmType).map((group) =>
          group.map((component) => ({
            name: t(component.name!),
            select() {
              selectedComponent.value = component;
            },
            isSelected: selectedComponent.value === component,
            type: "menu-item" as const,
          })),
        ),
        () => ({ type: "separator" as const }),
      ),
    );

    return {
      t,
      save() {
        updateConfig(configClone.value!);
        // hide first: saveConfig skips while an exclusive widget is shown
        wm.hide(props.config.wmId);
        saveConfig();
        pushHostConfig();
        focusGame();
      },
      cancel() {
        wm.hide(props.config.wmId);
        focusGame();
      },
      quit,
      isDark: computed(() => AppConfig().theme !== "light"),
      toggleTheme() {
        // live config for the look, clone so Save keeps it
        const theme = AppConfig().theme === "light" ? "dark" : "light";
        AppConfig().theme = theme;
        if (configClone.value) configClone.value.theme = theme;
      },
      menuItems,
      selectedComponent,
      configClone,
      configWidget,
      sectionTitle: computed(() => {
        const item = menuItems.value.find(
          (i) => i.type === "menu-item" && i.isSelected,
        );
        return item?.type === "menu-item" ? item.name : "";
      }),
    };
  },
});

function menuByType(type?: string) {
  switch (type) {
    case "stash-search":
      return [[SettingsStashSearch]];
    case "timer":
      return [[SettingsStopwatch]];
    case "item-check":
      return [[SettingsItemcheck, SettingsMaps]];
    case "price-check":
      return [[SettingsPricecheck]];
    case "library":
      return [[SettingsLibrary]];
    default:
      return [
        [SettingsHotkeys, SettingsChat],
        [SettingsGeneral],
        [SettingsPricecheck, SettingsMaps, SettingsItemcheck],
        [SettingsLeveling],
        [SettingsHelp, SettingsDebug, SettingsAbout],
      ];
  }
}

function flatJoin<T, J>(arr: T[][], joinEl: () => J) {
  const out: Array<T | J> = [];
  for (const nested of arr) {
    out.push(...nested);
    out.push(joinEl());
  }
  return out.slice(0, -1);
}
</script>

<style lang="postcss" module>
.backdrop {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.5rem;
}

.window {
  display: flex;
  width: 100%;
  max-width: 54rem;
  height: 100%;
  max-height: 38rem;
  overflow: hidden;
}

.sidebar {
  display: flex;
  flex-direction: column;
  min-width: 12rem;
  @apply p-4;
  border-right: 1px solid var(--divider);
  background: var(--card-bg);
}

.logo {
  @apply w-10 h-10 flex items-center justify-center;
  background: var(--surface-strong);
  border: 1px solid var(--card-border);
  box-shadow: var(--card-shadow);
}

/* like the character list: framed plate for the selected row, faint glow on hover */
.menu-item {
  text-align: left;
  @apply px-3 py-1.5 text-gray-400;
  font-family: FontinSmallCaps, FrizQuadrataC, sans-serif;
  font-size: 0.95rem;
  line-height: 1.1;
  border: 1px solid transparent;
  transition: color 0.15s;

  &:hover {
    @apply text-gray-100;
    background: var(--menu-hover-bg);
  }

  &.active {
    @apply text-gray-100;
    background: var(--menu-active-bg);
    border-color: var(--menu-active-border);
    box-shadow: var(--btn-shadow);
  }
}

.separator {
  @apply my-1.5 mx-3;
  height: 1px;
  background: linear-gradient(90deg, transparent, var(--divider), transparent);
}

/* ornamental rule under the title: fading line with a centre diamond */
.header {
  position: relative;

  &::after {
    content: "";
    position: absolute;
    left: 1.75rem;
    right: 1.75rem;
    bottom: 0;
    height: 1px;
    background: linear-gradient(90deg, transparent, var(--frame-corner) 50%, transparent);
  }
}

.quit-btn {
  @apply mt-auto px-3 py-2 rounded-xl text-gray-500 text-left;

  &:hover {
    @apply text-red-600;
    background: rgb(239 68 68 / 0.12);
  }
}
</style>
