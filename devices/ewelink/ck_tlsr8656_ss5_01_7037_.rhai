// eWeLink CK-TLSR8656-SS5-01(7037) — Zigbee CO sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["CK-TLSR8656-SS5-01(7037)", "CK-TLSR8656-Z123SE24DY-01(7037)"],
    model: "CK-TLSR8656-SS5-01(7037)",
    vendor: "eWeLink",
    white_label: [
        #{ model: "CK-TLSR8656-Z123SE24DY-01(7037)", vendor: "eWeLink", fingerprint: [#{ model_id: "CK-TLSR8656-Z123SE24DY-01(7037)", manufacturer_name: "eWeLink" }] },
    ],
    description: "Zigbee CO sensor",
    ota: true,
    extend: [
        sonoff::ewelink_battery(),
        ias_zone_alarm(#{ zone_type: "carbon_monoxide", zone_attributes: ["alarm_1"] }),
        numeric(#{
            name: "co",
            unit: "ppm",
            value_min: 0,
            value_max: 1000,
            cluster: "msCarbonMonoxide",
            attribute: "measuredValue",
            description: "The measured CO level",
            access: "STATE_GET",
        }),
        bind_cluster("genPollCtrl"),
    ],
    configure: [
        zcl::bind("msCarbonMonoxide", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining", "batteryVoltage"], #{ endpoint: 1 }),
        zcl::read("msCarbonMonoxide", ["measuredValue"], #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["zoneStatus", "zoneState", "iasCieAddr", "zoneId"], #{ endpoint: 1 }),
    ],
});
