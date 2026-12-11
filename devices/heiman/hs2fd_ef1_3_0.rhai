// Heiman HS2FD-EF1-3.0 — Fall Detection Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2FD-EF1-3.0").

import "local";

device(#{
    zigbee_model: ["HS2FD-EF1-3.0"],
    model: "HS2FD-EF1-3.0",
    vendor: "Heiman",
    description: "Fall Detection Sensor",
    extend: [
        local::radar_cluster(),
        local::radar_active_indicator(),
        local::radar_sub_region_enable(),
        local::radar_sense(),
        local::radar_cell_mounted_table(),
        local::radar_wall_mounted_table(),
        local::radar_sub_region_isolation_table(),
        local::sensitivity(#{
            lookup: [["Off", 0], ["LowSensitivity", 1], ["HighSensitivity", 2]],
            description: "0: Off, 1: Low sensitivity, 2: High sensitivity",
        }),
        enum_lookup(#{ name: "installation_method", lookup: [["WallMounted", 0], ["Ceiling", 1], ["RotateCeiling45", 2]],
            cluster: "heimanClusterRadar", attribute: "installationMethod",
            description: "0: Wall-mounted, 1: Ceiling, 2: Rotate ceiling 45°", access: "ALL" }),
    ],
    from_zigbee: [fz::identify()],
    to_zigbee: [],
    ota: true,
    exposes: [],
    configure: [
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::bind("heimanClusterRadar", #{ endpoint: 1 }),
        zcl::report("msOccupancySensing", "occupancy", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("heimanClusterRadar", ["cellMountedTable", "wallMountedTable", "subRegionIsolationTable"], #{ endpoint: 1 }),
    ],
    endpoints: [["default", 1]],
});
