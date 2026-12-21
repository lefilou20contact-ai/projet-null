package com.filou.projectnull;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.OptionsScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.network.chat.Component;

public final class ProjectNullMenuScreen extends Screen {
    public ProjectNullMenuScreen() {
        super(Component.literal("PROJECT: NULL"));
    }

    @Override
    protected void init() {
        int center = this.width / 2;
        int top = this.height / 2 - 12;
        int width = 220;
        int left = center - width / 2;

        addRenderableWidget(Button.builder(Component.literal("ENTRER DANS LE COMPLEXE"), button ->
                Minecraft.getInstance().setScreen(new SelectWorldScreen(this)))
                .bounds(left, top, width, 24).build());

        addRenderableWidget(Button.builder(Component.literal("ARCHIVES"), button ->
                Minecraft.getInstance().setScreen(new ProjectNullArchiveScreen(this)))
                .bounds(left, top + 31, width, 22).build());

        addRenderableWidget(Button.builder(Component.literal("PARAMÈTRES"), button ->
                Minecraft.getInstance().setScreen(new OptionsScreen(this, Minecraft.getInstance().options)))
                .bounds(left, top + 60, width, 22).build());

        addRenderableWidget(Button.builder(Component.literal("QUITTER"), button ->
                Minecraft.getInstance().stop())
                .bounds(left, top + 89, width, 22).build());
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        graphics.fill(0, 0, this.width, this.height, 0xFF090B0A);
        graphics.fill(0, 0, this.width, this.height / 2, 0xFF111713);
        for (int y = 0; y < this.height; y += 4) {
            graphics.fill(0, y, this.width, y + 1, 0x1600FF80);
        }
        graphics.drawCenteredString(this.font, "PROJECT: NULL", this.width / 2, this.height / 2 - 100, 0xFFE2E8DF);
        graphics.drawCenteredString(this.font, "ARCHIVE // SECTEUR 00", this.width / 2, this.height / 2 - 78, 0xFF7FA68A);
        graphics.drawCenteredString(this.font, "SIGNAL INSTABLE — ACCÈS NON CERTIFIÉ", this.width / 2, this.height / 2 - 58, 0xFFB2B7AD);
        super.render(graphics, mouseX, mouseY, delta);
        graphics.drawString(this.font, "C : ZOOM  |  BUILD ALPHA", 8, this.height - 16, 0xFF718078);
    }

    @Override
    public boolean shouldCloseOnEsc() {
        return false;
    }
}
