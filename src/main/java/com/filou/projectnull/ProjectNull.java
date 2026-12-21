package com.filou.projectnull;

import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerLifecycleEvents;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public final class ProjectNull implements ModInitializer {
    public static final String MOD_ID = "project_null";
    public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

    @Override
    public void onInitialize() {
        ServerLifecycleEvents.SERVER_STARTED.register(BackroomsWorld::onServerStarted);
        ProjectNullCommands.register();
        LOGGER.info("PROJECT: NULL initialisé. Le magasin attend son prochain monde...");
    }
}
