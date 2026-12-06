// Develco WISZB-134 — Window/door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "WISZB-134").

device(#{
    zigbee_model: ["WISZB-134"],
    model: "WISZB-134",
    vendor: "Develco",
    description: "Window/door sensor",
    ota: true,
    endpoints: #{ "default": 35 },

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low", "tamper"] }),
        battery(#{ voltage_to_percentage: "3V_2100", percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
    ],
});
