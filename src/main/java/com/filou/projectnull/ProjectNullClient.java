package com.filou.projectnull;

import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.screen.v1.ScreenEvents;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.Options;
import net.minecraft.resources.ResourceLocation;
import org.lwjgl.glfw.GLFW;

public final class ProjectNullClient implements ClientModInitializer {
    private static KeyMapping zoomKey;
    private static boolean zoomed;
    private static int previousFov = 70;

    @Override
    public void onInitializeClient() {
        zoomKey = KeyBindingHelper.registerKeyBinding(new KeyMapping(
                "key.project_null.zoom",
                GLFW.GLFW_KEY_C,
                KeyMapping.Category.MISC
        ));
        ScreenEvents.AFTER_INIT.register((client, screen, scaledWidth, scaledHeight) -> {
            if (screen instanceof TitleScreen) {
                client.setScreen(new ProjectNullMenuScreen());
            }
        });
        ClientTickEvents.END_CLIENT_TICK.register(client -> {
            while (zoomKey.consumeClick()) {
                if (client.options == null) return;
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
