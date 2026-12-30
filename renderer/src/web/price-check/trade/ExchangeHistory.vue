<template>
  <div>
    <div class="mb-2 flex pl-2 justify-between items-baseline text-gray-500">
      <span>{{ t(":exchange_history", [hours]) }}</span>
      <trade-links :get-link="makeTradeLink" />
    </div>
    <table class="table-stripped w-full">
      <thead>
        <tr class="text-left">
          <th class="trade-table-heading px-2">{{ t(":price") }}</th>
          <th class="trade-table-heading px-2 text-right">
            {{ t(":exchange_traded") }}
          </th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="row in history.prices" :key="row.currency">
          <td class="px-2">
            <div class="flex items-center gap-x-1">
              <span>{{ displayRounding(row.price, true) }}</span>
              <div class="w-6 h-6 flex items-center justify-center shrink-0">
                <core-currency-img :currency="row.currency" />
              </div>
            </div>
          </td>
          <td class="px-2 text-right">
            {{ displayRounding(row.traded, false, true) }}
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useI18nNs } from "@/web/i18n";
import { displayRounding } from "@/web/background/Prices";
import CoreCurrencyImg from "@/web/ui/CoreCurrencyImg.vue";
import type { ParsedItem } from "@/parser";
import type { ItemFilters } from "../filters/interfaces";
import type { ExchangeHistory } from "./exchange-history";
import { makeExchangeLink } from "./pathofexile-bulk";
import TradeLinks from "./TradeLinks.vue";

const props = defineProps<{
  history: ExchangeHistory;
  item: ParsedItem;
  filters: ItemFilters;
}>();

const { t } = useI18nNs("trade_result");

const hours = computed(() =>
  [props.history.until - 60 * 60, props.history.until]
    .map((time) =>
      new Date(time * 1000).toLocaleTimeString([], {
        hour: "2-digit",
        minute: "2-digit",
      }),
    )
    .join(" - "),
);

function makeTradeLink() {
  return makeExchangeLink(props.filters, props.item);
}
</script>
