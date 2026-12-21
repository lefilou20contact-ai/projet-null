package com.filou.projectnull;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.fabricmc.fabric.api.client.screen.v1.ScreenEvents;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;

public final class ProjectNullClient implements ClientModInitializer {
    private static final KeyMapping.Category CATEGORY =
            KeyMapping.Category.register(net.minecraft.resources.Identifier.fromNamespaceAndPath("project_null", "main"));
    private static KeyMapping zoomKey;
    private static boolean zoomed;
    private static int previousFov = 70;

    @Override
    public void onInitializeClient() {
        zoomKey = KeyMappingHelper.registerKeyMapping(new KeyMapping(
                "key.project_null.zoom",
                InputConstants.Type.KEYBOARD,
                InputConstants.KEY_C,
                CATEGORY
        ));

        ScreenEvents.AFTER_INIT.register((client, screen, scaledWidth, scaledHeight) -> {
            if (screen instanceof TitleScreen) {
                client.gui.setScreen(new ProjectNullMenuScreen());
            }
        });

        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (zoomKey.consumeClick()) {
                if (!zoomed) {
                    previousFov = client.options.fov().get();
                    client.options.fov().set(30);
                    zoomed = true;
                } else {
                    client.options.fov().set(previousFov);
                    zoomed = false;
                }
            }
        });
    }
}
