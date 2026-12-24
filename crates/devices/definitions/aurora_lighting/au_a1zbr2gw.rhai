// Aurora Lighting AU-A1ZBR2GW — AOne two gang wireless battery rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/aurora_lighting.ts, "AU-A1ZBR2GW").

import "rotary";

device(#{
    zigbee_model: ["2GBatteryDimmer50AU"],
    model: "AU-A1ZBR2GW",
    vendor: "Aurora Lighting",
    description: "AOne two gang wireless battery rotary dimmer",
    endpoints: #{ right: 1, left: 2 },
    multi_endpoint: true,

    exposes: [
        e::battery(),
        e::action(["on", "off", "brightness_step_up", "brightness_step_down", "color_temperature_step_up", "color_temperature_step_down"]),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: "3V_2100" }), fz::command_on(), fz::command_off(), fz::command_step(), fz::command_step_color_temperature()],

    extend: [
        rotary::extend_rotary(),
    ],

    configure: rotary::configure([1, 2]),
});
