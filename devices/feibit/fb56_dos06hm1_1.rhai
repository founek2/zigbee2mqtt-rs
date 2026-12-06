// Feibit FB56-DOS06HM1.1 — 3A / Nue Zigbee door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "FB56-DOS06HM1.1").

device(#{
    zigbee_model: ["FB56-DOS06HM1.1"],
    model: "FB56-DOS06HM1.1",
    vendor: "Feibit",
    description: "3A / Nue Zigbee door sensor",

    extend: [
        ias_warning(),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["alarm_1", "alarm_2", "tamper", "battery_low"] }),
    ],
});
