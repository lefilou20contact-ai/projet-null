package com.filou.projectnull;

import com.mojang.brigadier.CommandDispatcher;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.core.BlockPos;
import net.minecraft.network.chat.Component;
import net.minecraft.server.level.ServerPlayer;

public final class ProjectNullCommands {
    private ProjectNullCommands() {}

    public static void register() {
        CommandRegistrationCallback.EVENT.register((dispatcher, registryAccess, environment) ->
                registerCommands(dispatcher));
    }

    private static void registerCommands(CommandDispatcher<CommandSourceStack> dispatcher) {
        dispatcher.register(Commands.literal("projectnull")
                .then(Commands.literal("help").executes(ctx -> {
                    ctx.getSource().sendSuccess(() -> Component.literal(
                            "PROJECT: NULL | /projectnull status | /projectnull generate | /projectnull ping"),
                            false);
                    return 1;
                }))
                .then(Commands.literal("status").executes(ctx -> {
                    ctx.getSource().sendSuccess(() -> Component.literal(
                            "PROJECT: NULL alpha | Fabric 26.3 | génération Backrooms: disponible | compagnon: en développement"),
                            false);
                    return 1;
                }))
                .then(Commands.literal("ping").executes(ctx -> {
                    ctx.getSource().sendSuccess(() -> Component.literal(
                            "PROJECT: NULL // signal reçu. Quelque chose semble répondre dans les murs."),
                            false);
                    return 1;
                }))
                .then(Commands.literal("generate").requires(source -> source.hasPermission(2)).executes(ctx -> {
                    ServerPlayer player = ctx.getSource().getPlayerOrException();
                    BlockPos origin = player.blockPosition().offset(8, 0, 8);
                    boolean generated = BackroomsWorld.generate(player.serverLevel(), origin, false);
                    ctx.getSource().sendSuccess(() -> Component.literal(generated
                            ? "PROJECT: NULL // complexe généré à " + origin.toShortString()
                            : "Génération refusée : zone occupée ou marqueur déjà présent. Déplace-toi dans une zone dégagée."),
                            false);
                    return generated ? 1 : 0;
                }))
        );
    }
}
