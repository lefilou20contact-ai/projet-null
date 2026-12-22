package com.filou.projectnull;

import java.util.Random;

import net.minecraft.core.BlockPos;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;

/**
 * First playable slice: creates a liminal store and a connected yellow maze
 * near the world spawn. The marker below the floor makes generation idempotent.
 */
public final class BackroomsWorld {
    private static final BlockState FLOOR = Blocks.SMOOTH_STONE.defaultBlockState();
    // Use blocks present in the 26.3 mapped registry; custom textures will replace
    // these temporary materials once the asset pipeline is ready.
    private static final BlockState WALL = Blocks.OAK_PLANKS.defaultBlockState();
    private static final BlockState WALL_DARK = Blocks.SMOOTH_STONE.defaultBlockState();
    private static final BlockState CARPET = Blocks.OAK_PLANKS.defaultBlockState();
    private static final BlockState LIGHT = Blocks.SEA_LANTERN.defaultBlockState();

    private BackroomsWorld() {}

    public static void onServerStarted(MinecraftServer server) {
        // Generation is explicit through /projectnull generate so existing worlds
        // are never modified automatically on server startup.
        ProjectNull.LOGGER.info("PROJECT: NULL prêt. Utilise /projectnull generate dans une zone dégagée.");
    }

    /** Generates the test complex at a chosen position. Existing blocks are not overwritten. */
    public static boolean generate(ServerLevel level, BlockPos origin, boolean force) {
        BlockPos marker = origin.below();
        if (!force && level.getBlockState(marker).is(Blocks.LODESTONE)) return false;
        // Refuse to overwrite a populated area: cover the complete store and six-room maze footprint.
        if (!force) {
            for (int x = -7; x <= 11; x++) for (int y = 0; y <= 5; y++)
                for (int z = -5; z <= 55; z++) {
                    BlockState state = level.getBlockState(origin.offset(x, y, z));
                    if (!state.isAir()) return false;
                }
        }
        ProjectNull.LOGGER.info("Génération du magasin liminal PROJECT: NULL à {}", origin);
        buildStore(level, origin);
        buildBackrooms(level, origin.offset(0, 0, 7));
        level.setBlockAndUpdate(marker, Blocks.LODESTONE.defaultBlockState());
        return true;
    }

    private static void buildStore(ServerLevel level, BlockPos o) {
        int halfX = 7;
        int halfZ = 5;
        for (int x = -halfX; x <= halfX; x++) {
            for (int z = -halfZ; z <= halfZ; z++) {
                put(level, o.offset(x, 0, z), FLOOR);
                for (int y = 1; y <= 4; y++) {
                    boolean edge = Math.abs(x) == halfX || Math.abs(z) == halfZ;
                    put(level, o.offset(x, y, z), edge ? WALL : Blocks.AIR.defaultBlockState());
                }
                put(level, o.offset(x, 5, z), FLOOR);
            }
        }
        // Front entrance and rear passage are deliberately left open.
        for (int y = 1; y <= 2; y++) {
            put(level, o.offset(0, y, -halfZ), Blocks.AIR.defaultBlockState());
            put(level, o.offset(0, y, halfZ), Blocks.AIR.defaultBlockState());
        }
        // Uneven fluorescent ceiling panels.
        for (int x = -5; x <= 5; x += 5) {
            for (int z = -3; z <= 3; z += 3) put(level, o.offset(x, 4, z), LIGHT);
        }
        // Shelves and a counter.
        for (int z = -2; z <= 2; z += 2) {
            put(level, o.offset(-4, 1, z), WALL_DARK);
            put(level, o.offset(-3, 1, z), WALL_DARK);
            put(level, o.offset(4, 1, z), WALL_DARK);
            put(level, o.offset(3, 1, z), WALL_DARK);
        }
        for (int x = -2; x <= 2; x++) put(level, o.offset(x, 1, -3), Blocks.OAK_PLANKS.defaultBlockState());
        // A narrow path points toward the rear passage.
        for (int z = -4; z <= 5; z++) put(level, o.offset(0, 1, z), CARPET);
    }

    private static void buildBackrooms(ServerLevel level, BlockPos entrance) {
        Random random = new Random(level.getSeed() ^ 0x4E554C4CL);
        int roomCount = 6;
        int roomWidth = 11;
        int roomLength = 9;
        for (int room = 0; room < roomCount; room++) {
            int shiftX = (room % 2 == 0) ? 0 : 6;
            int baseX = -roomWidth / 2 + shiftX;
            int baseZ = room * (roomLength - 1);
            for (int x = 0; x < roomWidth; x++) {
                for (int z = 0; z < roomLength; z++) {
                    int wx = baseX + x;
                    int wz = baseZ + z;
                    put(level, entrance.offset(wx, 0, wz), WALL_DARK);
                    put(level, entrance.offset(wx, 1, wz), CARPET);
                    for (int y = 2; y <= 5; y++) {
                        boolean boundary = x == 0 || x == roomWidth - 1 || z == 0 || z == roomLength - 1;
                        put(level, entrance.offset(wx, y, wz),
                                boundary ? WALL : Blocks.AIR.defaultBlockState());
                    }
                    if (z == 4 && x == 5 && room % 2 == 0) {
                        put(level, entrance.offset(wx, 5, wz), LIGHT);
                    }
                }
            }
            if (room < roomCount - 1) {
                int doorwayX = (room % 2 == 0) ? 5 : 6;
                for (int y = 2; y <= 3; y++) {
                    put(level, entrance.offset(baseX + doorwayX, y, baseZ + roomLength - 1),
                            Blocks.AIR.defaultBlockState());
                }
            }
            int side = random.nextBoolean() ? 0 : roomWidth - 1;
            int sideZ = 2 + random.nextInt(5);
            for (int y = 2; y <= 3; y++) {
                put(level, entrance.offset(baseX + side, y, baseZ + sideZ),
                        Blocks.AIR.defaultBlockState());
            }
        }
        for (int z = -1; z <= 2; z++) {
            for (int x = -1; x <= 1; x++) {
                put(level, entrance.offset(x, 0, z), WALL_DARK);
                put(level, entrance.offset(x, 1, z), CARPET);
                for (int y = 2; y <= 4; y++) {
                    put(level, entrance.offset(x, y, z), Blocks.AIR.defaultBlockState());
                }
            }
        }
    }

    /**
     * Place without neighbour-physics propagation. This structure is decorative
     * during generation; flag 2 still sends the block update to clients while
     * avoiding thousands of expensive neighbour notifications.
     */
    private static void put(ServerLevel level, BlockPos pos, BlockState state) {
        level.setBlock(pos, state, 2);
    }
}
