<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { onMount } from "svelte";

    // パッチ定義
    type Patch = {
        id: string;
        name: string;
        enabled: boolean;
    };

    let patches: Patch[] = [];

	onMount(async () => {
		try {
			patches = await invoke<Patch[]>("load_patches");
		} catch (e) {
			console.error(e);
		}
	});

    async function sendPatchState(patch: Patch) {
        await invoke("set_patch_enabled", {
            id: patch.id,
            enabled: patch.enabled
        });
    }
</script>

<div class="container">
    {#each patches as patch (patch.id)}
        <div class="patch">
            <div class="patch-name">
                {patch.name}
            </div>

            <div class="radio-group">
                <label>
                    <input
                        type="radio"
                        name={patch.id}
                        value={true}
                        bind:group={patch.enabled}
                        on:change={() => sendPatchState(patch)}
                    />
                    ON
                </label>

                <label>
                    <input
                        type="radio"
                        name={patch.id}
                        value={false}
                        bind:group={patch.enabled}
                        on:change={() => sendPatchState(patch)}
                        checked={!patch.enabled}
                    />
                    OFF
                </label>
            </div>
        </div>
    {/each}
</div>

<style>
    .container {
        padding: 16px;
    }

    .patch {
        margin-bottom: 20px;
    }

    .patch-name {
        font-weight: bold;
        margin-bottom: 6px;
    }

    .radio-group {
        display: flex;
        gap: 16px;
    }
</style>