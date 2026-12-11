"""m.electricityMeter / m.gasMeter: their options, and the `fzMetering` /
`fzElectricalMeasurement` converters some vendors pass (herdsman's own, a copy of it, or one local
to the device file: translations.local_converters.METER_LOCAL)."""

import json
import re

from ... import sources
from ...errors import Unsupported
from ...rhai import plain
from ...translations.local_converters import METER_LOCAL
from ..context import current
from .values import ArgTable, one_of


def meter_part(v, keys=("change", "divisor", "multiplier", "min", "max")):
    if isinstance(v, bool):
        return json.dumps(v)
    if isinstance(v, dict) and set(v) <= set(keys):
        return "#{ " + ", ".join(f"{k}: {json.dumps(x)}" for k, x in v.items()) + " }"
    raise Unsupported(f"electricityMeter value {v}")


def meter_power(v):
    """`power: {cluster: "metering" | "electrical", ...}`"""
    if isinstance(v, dict) and v.get("cluster") not in (None, "metering", "electrical"):
        raise Unsupported(f"electricityMeter power cluster {v['cluster']}")
    return meter_part(v, ("change", "divisor", "multiplier", "min", "max", "cluster"))


def _fz_source(v):
    return re.sub(r"\s+", " ", (v.get("convert") or {}).get("fn", "")) if isinstance(v, dict) else ""


def _normalized_js(src):
    """JavaScript without comments, whitespace and the module prefixes TypeScript adds
    (`(0, utils_1.f)` / `utils.f` -> `f`), to tell copies of a converter apart from changes."""
    src = re.sub(r"//[^\n]*", "", src)
    src = re.sub(r"\(0, \w+\.(\w+)\)", r"\1", src)
    src = re.sub(r"\butils(?:_1)?\.", "", src)
    return re.sub(r"\s+", "", src)


def copy_of_fz(v, name):
    """Whether `v` (a dumped converter) is herdsman's `fz.<name>` copied verbatim."""
    # the source as dumped, with its line breaks (`//` comments end at them)
    src = (v.get("convert") or {}).get("fn", "") if isinstance(v, dict) else ""
    return bool(src) and _normalized_js(src) == _normalized_js(sources.fz_convert_source(name))


def meter_local(v):
    """`false` and the local converter for the script's `from_zigbee`, when `v` is one of
    METER_LOCAL's."""
    src = (v.get("convert") or {}).get("fn", "") if isinstance(v, dict) else ""
    ctx = current()
    for file, needle, rhai in METER_LOCAL:
        if ctx.file == file and needle in src:
            ctx.local_fz.append(rhai)
            return "false"
    return None


def meter_fz_metering(v):
    """`fzMetering`: develco.fz.metering (fz.metering unless currentSummDelivered is 0); a copy
    of fz.metering is the default."""
    src = _fz_source(v)
    if "msg.data.currentSummDelivered !== 0" in src and "fz.metering.convert" in src:
        return "develco::fz_metering()"
    if copy_of_fz(v, "metering"):
        return None
    local = meter_local(v)
    if local:
        return local
    raise Unsupported("m.electricityMeter fzMetering")


def meter_fz_default_electrical(v):
    """`fzElectricalMeasurement`: develco.fz.electrical_measurement guards fz.electrical_measurement
    with `!Number.isNaN(..)` of decoded integers, which always holds: the default converter."""
    src = _fz_source(v)
    if "Number.isNaN(msg.data.rmsVoltage)" in src and "fz.electrical_measurement.convert" in src:
        return None
    if copy_of_fz(v, "electrical_measurement"):
        return None
    local = meter_local(v)
    if local:
        return local
    raise Unsupported("m.electricityMeter fzElectricalMeasurement")


def _default_type(v):
    if v != "electricity":
        raise Unsupported(f"electricityMeter type {v}")


ELECTRICITY_METER_ARGS: ArgTable = {
    "fzMetering": ("fz_metering", meter_fz_metering),
    "fzElectricalMeasurement": ("fz_electrical_measurement", meter_fz_default_electrical),
    "cluster": ("cluster", one_of("electricityMeter cluster", ("electrical", "both", "metering"))),
    "power": ("power", meter_power),
    **{k: (k, meter_part) for k in ("voltage", "current", "energy")},
    "acFrequency": ("ac_frequency", meter_part),
    "producedEnergy": ("produced_energy", meter_part),
    "powerFactor": ("power_factor", meter_part),
    "apparentPower": ("apparent_power", meter_part),
    "threePhase": ("three_phase", plain),
    "electricalMeasurementType": ("electrical_measurement_type", one_of("electricityMeter type", ("ac", "dc", "both"))),
    "type": (None, _default_type),
    "configureReporting": ("configure_reporting", plain),
    "endpointNames": ("endpoint_names", plain),
    "tariffs": ("tariffs", plain),
    "status": ("status", plain),
    "extendedStatus": ("extended_status", plain),
}
# m.gasMeter(): genericMeter with type gas (gas_meter applies gasMeter's defaults)
GAS_METER_ARGS = {
    k: v for k, v in ELECTRICITY_METER_ARGS.items() if k not in ("fzMetering", "fzElectricalMeasurement", "type")
}
