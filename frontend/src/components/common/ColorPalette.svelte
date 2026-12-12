<script lang="ts">
  import {PaletteIcon} from "phosphor-svelte";
  import {ColorUtils} from "$utils";

  let {value, onchange}: {value: string; onchange: (color: string) => void} = $props();

  const custom = $derived(!ColorUtils.PRESET_COLORS.some((color) => color.toLowerCase() === value.toLowerCase()));
</script>

<div class="palette" role="group" aria-label="颜色">
  {#each ColorUtils.PRESET_COLORS as color (color)}
    <button
      aria-label={color}
      aria-pressed={!custom && value.toLowerCase() === color.toLowerCase()}
      class="swatch"
      class:on={!custom && value.toLowerCase() === color.toLowerCase()}
      onclick={() => onchange(color)}
      style:background={color}
      title={color}
      type="button"
    ></button>
  {/each}

  <label
    class="swatch custom"
    class:on={custom}
    style:background={custom ? value : "var(--color-page)"}
    style:color={custom ? ColorUtils.readableTextColor(value) : "var(--text-color-secondary)"}
    title="自定义颜色"
  >
    <PaletteIcon size="16" weight="fill" />
    <input
      aria-label="自定义颜色"
      class="picker"
      oninput={(e) => onchange(e.currentTarget.value)}
      type="color"
      {value}
    />
  </label>
</div>

<style>
  .palette {
    display: grid;
    grid-template-columns: repeat(4, 30px);
    gap: var(--space-xs);
  }

  .swatch {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: none;
    border-radius: var(--radius-md);
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.16);
    cursor: pointer;
  }

  .swatch.on {
    outline: 2px solid var(--color-primary);
    outline-offset: 2px;
  }

  .custom {
    background: var(--color-page);
  }

  .picker {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
    cursor: pointer;
  }
</style>
