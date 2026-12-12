<script lang="ts">
  import {attendanceStatusStore} from "$stores/attendanceStatusStore.svelte.js";
  import {ColorUtils} from "$utils";

  let {id = 0, selected = false}: {id: number; selected?: boolean} = $props();
  const attendanceStatus = $derived(attendanceStatusStore.attendanceStatus(id));
  const background = $derived(attendanceStatus.color);
  const color = $derived(ColorUtils.readableTextColor(attendanceStatus.color));
</script>

<span class="badge" class:selected style:background style:color>
  {attendanceStatus.name}
</span>
