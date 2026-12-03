<template>
  <widget
    :config="config"
    :hideable="false"
    :removable="false"
    move-handles="corners"
    v-slot="{ isEditing }"
  >
    <div class="widget-default-style">
      <div class="p-2 flex gap-1.5 items-center">
        <template v-for="widget in widgets" :key="widget.wmId">
          <button
            @click="toggle(widget)"
            :class="widget.wmWants === 'show' ? 'btn-primary' : 'btn'"
            class="whitespace-nowrap"
          >
            <i
              v-if="widget.icon"
              class="fas align-bottom"
              :class="widget.icon"
            />
            <template v-if="widget.title">{{ widget.title }}</template>
          </button>
        </template>
        <button
          class="btn-round"
          :title="isDark ? t('Light mode') : t('Dark mode')"
          @click="toggleTheme"
        >
          <i class="fas" :class="isDark ? 'fa-sun' : 'fa-moon'"></i>
        </button>
        <ui-popover>
          <template #target>
            <button class="btn-round">
              <i class="fas fa-ellipsis-h"></i>
            </button>
          </template>
          <template #content>
            <div class="flex flex-col justify-center text-base">
              <div
                class="text-gray-600 text-sm px-1 select-none whitespace-nowrap"
              >
                {{ t(":add") }}
              </div>
              <button
                v-for="spec in instantiableWidgets"
                :key="spec.type"
                class="text-left hover:bg-gray-700 rounded-lg px-2 py-0.5 whitespace-nowrap"
                @click="createOfType(spec.type)"
              >
                {{ t(spec.trNameKey ?? spec.type) }}
              </button>
            </div>
          </template>
        </ui-popover>
      </div>
      <div v-if="isEditing" class="text-gray-100 px-2 pb-1 whitespace-nowrap">
        <ui-toggle v-model="config.alwaysShow">{{
          t(":always_show")
        }}</ui-toggle>
      </div>
      <div v-else class="px-2 pb-2">
        <textarea
          class="px-3 py-1.5 bg-gray-900 rounded-xl border border-gray-700 resize-none block w-full"
          rows="1"
          spellcheck="false"
          :placeholder="t(':price_check')"
          @input="handleItemPaste"
        ></textarea>
      </div>
    </div>
  </widget>
</template>

<script lang="ts">
import { defineComponent, PropType, computed, inject } from "vue";
import UiToggle from "@/web/ui/UiToggle.vue";
import UiPopover from "@/web/ui/Popover.vue";
import {
  Widget as IWidget,
  WidgetManager,
  WidgetMenu,
  WidgetSpec,
} from "./interfaces";
import { registry } from "./widget-registry";
import { Host } from "@/web/background/IPC";
import Widget from "./Widget.vue";
import { useI18nNs } from "@/web/i18n";
import { AppConfig, saveConfig } from "@/web/Config";

export default defineComponent({
  widget: {
    type: "menu",
    instances: "single",
    initInstance: (): WidgetMenu => {
      return {
        wmId: 0,
        wmType: "menu",
        wmTitle: "",
        wmWants: "show",
        wmZorder: 1,
        wmFlags: ["invisible-on-blur", "menu::skip"],
        anchor: {
          pos: "tl",
          x: 5,
          y: 5,
        },
        alwaysShow: false,
      };
    },
  } satisfies WidgetSpec,
  components: { Widget, UiToggle, UiPopover },
  props: {
    config: {
      type: Object as PropType<WidgetMenu>,
      required: true,
    },
  },
  setup(props) {
    const wm = inject<WidgetManager>("wm")!;

    const widgets = computed(() => {
      return wm.widgets.value
        .filter(
          (widget) =>
            !widget.wmFlags.includes("menu::skip") &&
            (props.config.alwaysShow || widget.wmWants === "hide"),
        )
        .map((widget) => {
          const regexMatch = widget.wmTitle.match(
            /^(?:\{icon=(?<icon>[^}]+)\}\s*)?(?<title>.*)$/,
          );
          return {
            wmId: widget.wmId,
            wmWants: widget.wmWants,
            title:
              regexMatch?.groups!.title ||
              (!regexMatch?.groups!.icon ? `#${widget.wmId}` : undefined),
            icon: regexMatch?.groups!.icon,
          };
        });
    });

    const { t } = useI18nNs("widget_menu");

    return {
      t,
      widgets,
      instantiableWidgets: computed(() => {
        return registry.widgets
          .filter(({ widget }) => widget.instances === "multi")
          .map(({ widget }) => widget);
      }),
      isDark: computed(() => AppConfig().theme !== "light"),
      toggleTheme() {
        const config = AppConfig();
        config.theme = config.theme === "light" ? "dark" : "light";
        saveConfig();
      },
      createOfType(type: string) {
        wm.create(type);
      },
      toggle(widget: Pick<IWidget, "wmId" | "wmWants">) {
        if (widget.wmWants === "hide") {
          wm.show(widget.wmId);
        } else {
          wm.hide(widget.wmId);
        }
      },
      handleItemPaste(e: Event) {
        const target = e.target as HTMLInputElement;
        const inputRect = target.getBoundingClientRect();
        Host.selfDispatch({
          name: "MAIN->CLIENT::item-text",
          payload: {
            clipboard: target.value,
            position: {
              x: window.screenX + inputRect.x + inputRect.width / 2,
              y: window.screenY + inputRect.y + inputRect.height / 2,
            },
            focusOverlay: true,
            target: "price-check",
          },
        });
        target.value = "";
      },
    };
  },
});
</script>
