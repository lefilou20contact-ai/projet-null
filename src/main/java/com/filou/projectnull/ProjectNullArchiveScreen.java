package com.filou.projectnull;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

public final class ProjectNullArchiveScreen extends Screen {
    private final Screen parent;

    public ProjectNullArchiveScreen(Screen parent) {
        super(Component.literal("PROJECT: NULL // ARCHIVES"));
        this.parent = parent;
    }

    @Override
    protected void init() {
        addRenderableWidget(Button.builder(Component.literal("RETOUR"), button ->
                Minecraft.getInstance().gui.setScreen(parent))
                .bounds(this.width / 2 - 100, this.height - 48, 200, 22).build());
    }

    @Override
    public void extractRenderState(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float delta) {
        graphics.fill(0, 0, this.width, this.height, 0xFF080A09);
        graphics.centeredText(this.font, "ARCHIVES // DONNÉES RÉCUPÉRÉES", this.width / 2, 48, 0xFFE2E8DF);
        graphics.text(this.font, "DOSSIER 0001 : LE MAGASIN", 30, 100, 0xFFB6C7B8);
        graphics.text(this.font, "ÉTAT : ACCÈS AUX BACKROOMS EN COURS DE TEST", 30, 120, 0xFF829B89);
        graphics.text(this.font, "DOSSIER 0002 : PRÉSENCE NON IDENTIFIÉE", 30, 160, 0xFFB6C7B8);
        graphics.text(this.font, "ÉTAT : SIGNAL NON CONFIRMÉ", 30, 180, 0xFF829B89);
        super.extractRenderState(graphics, mouseX, mouseY, delta);
    }
}
