<script lang="ts">
  interface Props {
    titulo: string;
    mensaje: string;
  }
  let { titulo, mensaje }: Props = $props();
</script>

<div class="mvx-card mvx-stack-sm" role="status">
  <h3 class="mvx-h3">{titulo}</h3>
  <p class="mvx-sub">{mensaje}</p>
</div>
