// SONOFF ZBMINIL2 — Zigbee smart switch (no neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// The external switch trigger mode (edge / pulse) needs firmware 1.0.19. herdsman's genPollCtrl
// unbind only applies to binds zigbee2mqtt made before; nothing here binds it.

device(#{
    zigbee_model: ["ZBMINIL2"],
    model: "ZBMINIL2",
    vendor: "SONOFF",
    description: "Zigbee smart switch (no neutral)",
    ota: true,
    extend: [
        on_off(),
        sonoff::ewelink_cluster(),
        sonoff::when_firmware(
            sonoff::external_switch_trigger_mode(#{ values: ["edge", "pulse"] }),
            "1.0.19",
            #{ model_id: "ZBMINIL2" },
        ),
    ],
    configure: [
        // the trigger type (0xFC11/0x0016, 0x00 = edge / rocker, 0x01 = pulse / momentary)
        sonoff::if_firmware("1.0.19", #{ model_id: "ZBMINIL2" }, [
            zcl::bind(sonoff::CLUSTER, #{ endpoint: 1 }),
            zcl::read(sonoff::CLUSTER, ["externalTriggerMode"], #{ endpoint: 1 }),
        ]),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
