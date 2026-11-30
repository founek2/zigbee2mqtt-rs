// Ecolink FFZB1-SM-ECO — Audio Detector: Listens for the siren tone from a UL listed smoke detector in your home and sends signal to your Zigbee HUB
// Port of the zigbee-herdsman-converters definition (src/devices/ecolink.ts, "FFZB1-SM-ECO").

device(#{
    zigbee_model: ["FFZB1-SM-ECO"],
    model: "FFZB1-SM-ECO",
    vendor: "Ecolink",
    description: "Audio Detector: Listens for the siren tone from a UL listed smoke detector in your home and sends signal to your Zigbee HUB",

    extend: [
        temperature(),
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage_to_percentage: #{ min: 2200, max: 3000 }, voltage: true, percentage_reporting: false }),
    ],
});
