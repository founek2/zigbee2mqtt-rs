// Task Lighting T-TWAV-60W-PSR — WAV smart receiver LED lighting controller
// Port of the zigbee-herdsman-converters definition (src/devices/task_lighting.ts, "T-TWAV-60W-PSR").

device(#{
    zigbee_model: ["WAV Smart Receiver"],
    model: "T-TWAV-60W-PSR",
    vendor: "Task Lighting",
    description: "WAV smart receiver LED lighting controller",

    extend: [
        light(#{ color_temp: #{ range: [150, 500] }, color: true }),
    ],
});
