// Besisglas MS01 — Battery-powered 24GHz radar presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/besisglas.ts, "MS01").

device(#{
    fingerprint: [
        #{ model_id: "MS01", manufacturer_name: "zbeacon" },
    ],
    model: "MS01",
    vendor: "Besisglas",
    description: "Battery-powered 24GHz radar presence sensor",

    extend: [
        identify(),
        battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
