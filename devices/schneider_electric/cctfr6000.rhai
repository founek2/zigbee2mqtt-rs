// Schneider Electric CCTFR6000 — Wiser underfloor heating controller
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCTFR6000").

device(#{
    zigbee_model: ["UFH"],
    model: "CCTFR6000",
    vendor: "Schneider Electric",
    description: "Wiser underfloor heating controller",
    white_label: [
        #{ vendor: "Schneider Electric", model: "CCTFR6600" },
        #{ vendor: "Schneider Electric", model: "CCTFR6610" },
    ],
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["6", 6], ["7", 7], ["8", 8]] }),
        custom_cluster("schneiderCycleTime", 65302, #{ "demandPercentage": #{ id: 0, type: 32, manufacturer_code: 4190 }, "cycleTime": #{ id: 16, type: 33, manufacturer_code: 4190 }, "minCycleTime": #{ id: 17, type: 33, manufacturer_code: 4190 }, "maxCycleTime": #{ id: 18, type: 33, manufacturer_code: 4190 }, "statusFlags": #{ id: 32, type: 24, manufacturer_code: 4190 } }, #{ manufacturer_code: 4190 }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"] }),
        numeric(#{ name: "demand_percentage", cluster: "schneiderCycleTime", attribute: "demandPercentage", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", unit: "%", value_min: 0, value_max: 100, value_step: 1, description: "Heating demand as share of the cycle time. The relay only closes while the channel state is ON and the demand is above 0; 100 keeps the relay closed permanently.", manufacturer_code: 4190 }),
        numeric(#{ name: "cycle_time", cluster: "schneiderCycleTime", attribute: "cycleTime", endpoint_names: ["1", "2", "3", "4", "5", "6", "7", "8"], access: "ALL", unit: "s", value_min: 300, value_max: 3200, value_step: 1, entity_category: "config", description: "Length of the time-proportional switching cycle (factory default 1800 s for heating channels, 600 s for pump and boiler).", manufacturer_code: 4190 }),
    ],
});
