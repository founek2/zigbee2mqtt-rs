// Tuya TS0301_dual_rail_2 — Top-down bottom-up single control shade
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0301_dual_rail_2").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0301", manufacturer_name: "_TZE200_eatmkx5j" },
    ],
    model: "TS0301_dual_rail_2",
    vendor: "Tuya",
    description: "Top-down bottom-up single control shade",
    white_label: [
        #{ vendor: "Yoolax", model: "Day-Night Shade", description: "Top-down bottom-up day/night shade", fingerprint: [#{ manufacturer_name: "_TZE200_eatmkx5j" }] },
    ],

    exposes: [
        e::cover().with_position().with_description("Unified position"),
        e::cover().with_position().with_description("Bottom rail").with_endpoint("bottom"),
        e::cover().with_position().with_description("Top rail").with_endpoint("top"),
    ],

    from_zigbee: [local::fz_dual_rail()],
    to_zigbee: [local::tz_dual_rail()],

    extend: [
        device_endpoints(#{ endpoints: [["bottom", 1], ["top", 1]] }),
        battery(),
    ],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
