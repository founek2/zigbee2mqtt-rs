// Halo Smart Labs HALO+ — Halo+ smart smoke & CO detector with weather radio
// Port of the zigbee-herdsman-converters definition (src/devices/halo_smart_labs.ts, "HALO+").

import "halo";

device(#{
    zigbee_model: ["halo+", "haloWX", "SABDA1"],
    model: "HALO+",
    vendor: "Halo Smart Labs",
    description: "Halo+ smart smoke & CO detector with weather radio",
    version: "0.0.1",
    disable_default_response: true,

    extend: [
        halo::common(),
        custom_cluster("haloWeather", 64771, #{ "weatherAlertStatus": #{ id: 0, type: 48 }, "weatherMute": #{ id: 1, type: 16 }, "weatherLocation": #{ id: 2, type: 35 }, "weatherEvent1": #{ id: 3, type: 27 }, "weatherEvent2": #{ id: 4, type: 27 }, "weatherEvent3": #{ id: 5, type: 27 }, "weatherStation": #{ id: 6, type: 32 }, "weatherStationRssi1": #{ id: 7, type: 32 }, "weatherStationRssi2": #{ id: 8, type: 32 }, "weatherStationRssi3": #{ id: 9, type: 32 }, "weatherStationRssi4": #{ id: 10, type: 32 }, "weatherStationRssi5": #{ id: 11, type: 32 }, "weatherStationRssi6": #{ id: 12, type: 32 }, "weatherStationRssi7": #{ id: 13, type: 32 } }, #{ manufacturer_code: 4609, commands: #{ "weatherScan": #{ id: 0, parameters: [] }, "weatherRadioPlay": #{ id: 3, parameters: [#{ "name": "value", "type": 32 }] } } }),
        halo::weather(),
    ],

    // the light's colour capabilities and range, which the device doesn't report
    configure: [
        zcl::computed(|meta| if meta.device.get_endpoint(2) != () {
            [zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 0x09, colorTempPhysicalMin: 153, colorTempPhysicalMax: 500 }, #{ endpoint: 2 })]
        } else { [] }),
    ],
});
