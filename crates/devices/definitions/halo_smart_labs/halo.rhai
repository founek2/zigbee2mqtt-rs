// Halo Smart Labs HALO — Halo smart smoke & CO detector
// Port of the zigbee-herdsman-converters definition (src/devices/halo_smart_labs.ts, "HALO").

import "halo";

device(#{
    zigbee_model: ["halo"],
    model: "HALO",
    vendor: "Halo Smart Labs",
    description: "Halo smart smoke & CO detector",
    version: "0.0.1",
    disable_default_response: true,

    extend: [
        halo::common(),
    ],

    // the light's colour capabilities and range, which the device doesn't report
    configure: [
        zcl::computed(|meta| if meta.device.get_endpoint(2) != () {
            [zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 0x09, colorTempPhysicalMin: 153, colorTempPhysicalMax: 500 }, #{ endpoint: 2 })]
        } else { [] }),
    ],
});
