<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";

    // パッチ定義
    type Patch = {
        id: string;
        name: string;
        enabled: boolean;
    };

    let patches: Patch[] = [
        {
            id: "AvoidMoveReq",
            name: "移動情報送信無効",
            enabled: false
        },
        {
            id: "AvoidBattle",
            name: "バトル回避",
            enabled: false
        }
    ];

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
                    有効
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
                    無効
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