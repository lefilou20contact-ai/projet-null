package com.filou.projectnull;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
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
        int buttonWidth = 220;
        int left = center - buttonWidth / 2;
        Minecraft client = Minecraft.getInstance();

        addRenderableWidget(Button.builder(Component.literal("ENTRER DANS LE COMPLEXE"), button ->
                client.gui.setScreen(new SelectWorldScreen(this)))
                .bounds(left, top, buttonWidth, 24).build());

        addRenderableWidget(Button.builder(Component.literal("ARCHIVES"), button ->
                client.gui.setScreen(new ProjectNullArchiveScreen(this)))
                .bounds(left, top + 31, buttonWidth, 22).build());

        addRenderableWidget(Button.builder(Component.literal("PARAMÈTRES"), button ->
                client.gui.setScreen(new OptionsScreen(this, client.options)))
                .bounds(left, top + 60, buttonWidth, 22).build());

        addRenderableWidget(Button.builder(Component.literal("QUITTER"), button ->
                client.stop())
                .bounds(left, top + 89, buttonWidth, 22).build());
    }

    @Override
    public void extractRenderState(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float delta) {
        graphics.fill(0, 0, this.width, this.height, 0xFF090B0A);
        graphics.fill(0, 0, this.width, this.height / 2, 0xFF111713);
        // Sparse, static scanlines: avoid hundreds of draw calls every frame
        // on low-memory integrated graphics.
        for (int i = 1; i <= 12; i++) {
            int y = this.height * i / 13;
            graphics.fill(0, y, this.width, y + 1, 0x1000FF80);
        }
        graphics.centeredText(this.font, "PROJECT: NULL", this.width / 2, this.height / 2 - 100, 0xFFE2E8DF);
        graphics.centeredText(this.font, "ARCHIVE // SECTEUR 00", this.width / 2, this.height / 2 - 78, 0xFF7FA68A);
        graphics.centeredText(this.font, "SIGNAL INSTABLE — ACCÈS NON CERTIFIÉ", this.width / 2, this.height / 2 - 58, 0xFFB2B7AD);
        super.extractRenderState(graphics, mouseX, mouseY, delta);
        graphics.text(this.font, "C : ZOOM  |  BUILD ALPHA", 8, this.height - 16, 0xFF718078);
    }

    @Override
    public boolean shouldCloseOnEsc() {
        return false;
    }
}
