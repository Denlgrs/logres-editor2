<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { onMount } from "svelte";

	import { Switch } from '@skeletonlabs/skeleton-svelte';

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
        <div class="patch
			flex justify-between items-center
			hover:bg-gray-800 transition
			border border-gray-700 shadow-md
			px-4 py-2 rounded-xl
			">
            <div class="patch-name text-gray-100">
                {patch.name}
            </div>

			<div class="right-0">
				<Switch checked={patch.enabled} onCheckedChange={(details) => {
					patch.enabled = details.checked;
					sendPatchState(patch);
				}}>
					<Switch.Control>
						<Switch.Thumb />
					</Switch.Control>
					<Switch.HiddenInput />
				</Switch>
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
</style>