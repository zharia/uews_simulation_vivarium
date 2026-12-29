"""Regression tests for the natural-weather evidence recorder."""

from __future__ import annotations

import json
import tempfile
import unittest
from pathlib import Path

from scripts.natural_weather_observation import main, validate_samples


def sample(minute: int, regime: str, cloud: float) -> dict[str, object]:
    return {
        "minute": minute,
        "regime": regime,
        "temperature_c": 29.0,
        "humidity": 0.88,
        "cloud_cover": cloud,
        "rain_rate_mm_per_hour": 0.0,
        "wind_x": 0.55,
        "wind_z": 0.12,
    }


def weather_log(samples: list[dict[str, object]]) -> str:
    return "\n".join(
        "WEATHER_OBSERVATION "
        f"minute={item['minute']} regime={item['regime']} temp_c={item['temperature_c']:.3f} "
        f"humidity={item['humidity']:.4f} cloud={item['cloud_cover']:.4f} "
        f"rain_mm_per_hour={item['rain_rate_mm_per_hour']:.3f} "
        f"wind_x={item['wind_x']:.4f} wind_z={item['wind_z']:.4f}"
        for item in samples
    ) + "\n"


class NaturalWeatherObservationTests(unittest.TestCase):
    def valid_samples(self) -> list[dict[str, object]]:
        return [
            sample(0, "Fair", 0.38),
            sample(10, "Fair", 0.43),
            sample(20, "Fair", 0.47),
            sample(30, "Unsettled", 0.50),
            sample(40, "Unsettled", 0.52),
            sample(50, "Unsettled", 0.54),
            sample(60, "Wet", 0.56),
        ]

    def test_requires_seven_ordered_ten_minute_observations(self) -> None:
        with self.assertRaisesRegex(ValueError, "found 6"):
            validate_samples(self.valid_samples()[:-1])

        duplicate = self.valid_samples()
        duplicate[5] = sample(40, "Unsettled", 0.54)
        with self.assertRaisesRegex(ValueError, "unique ordered"):
            validate_samples(duplicate)

    def test_requires_natural_regime_and_cloud_variation(self) -> None:
        wrong_start = self.valid_samples()
        wrong_start[0] = sample(0, "Unsettled", 0.38)
        with self.assertRaisesRegex(ValueError, "start in Fair"):
            validate_samples(wrong_start)

        flat = [sample(i * 10, "Fair", 0.38) for i in range(7)]
        with self.assertRaisesRegex(ValueError, "did not visibly vary"):
            validate_samples(flat)

    def test_rejects_non_finite_and_out_of_range_weather_values(self) -> None:
        cases = [
            ("humidity", float("nan"), "Non-finite humidity"),
            ("cloud_cover", 1.01, "Cloud cover outside"),
            ("humidity", -0.01, "Humidity outside"),
            ("rain_rate_mm_per_hour", -0.1, "Negative rainfall"),
            ("wind_x", float("inf"), "Non-finite wind_x"),
            ("temperature_c", float("-inf"), "Non-finite temperature_c"),
        ]
        for field, value, message in cases:
            with self.subTest(field=field, value=value):
                samples = self.valid_samples()
                samples[3][field] = value
                with self.assertRaisesRegex(ValueError, message):
                    validate_samples(samples)

    def test_rejects_unknown_weather_regime(self) -> None:
        samples = self.valid_samples()
        samples[2]["regime"] = "Cyclone"
        with self.assertRaisesRegex(ValueError, "Unknown weather regime"):
            validate_samples(samples)

    def test_cli_accepts_all_five_arguments_and_writes_evidence(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            log_path = root / "application.log"
            output_path = root / "natural-weather.json"
            end_frame = root / "post-observation.png"
            end_output = root / "recorded-end-frame.png"
            log_path.write_text(weather_log(self.valid_samples()), encoding="utf-8")
            end_frame.write_bytes(b"test-frame")

            result = main(
                [
                    str(log_path),
                    str(output_path),
                    str(end_frame),
                    str(end_output),
                    "165",
                ]
            )

            self.assertEqual(result, 0)
            report = json.loads(output_path.read_text(encoding="utf-8"))
            self.assertEqual(report["wall_observation_seconds"], 165.0)
            self.assertEqual(report["sample_count"], 7)
            self.assertEqual(report["samples"][-1]["minute"], 60)
            self.assertEqual(end_output.read_bytes(), b"test-frame")

    def test_cli_rejects_wrong_argument_count(self) -> None:
        with self.assertRaisesRegex(SystemExit, "LOG OUTPUT_JSON"):
            main(["one", "two", "three", "four"])

    def test_integrated_day_requires_weather_regimes_and_causal_phases(self) -> None:
        from scripts.natural_weather_observation import validate_integrated_day

        samples = []
        for minute in range(1_441):
            if minute < 200:
                regime, rain, cloud = "Fair", 0.0, 0.20
            elif minute < 400:
                regime, rain, cloud = "TradeWind", 0.0, 0.35
            elif minute < 600:
                regime, rain, cloud = "Unsettled", 2.0, 0.58
            elif minute < 800:
                regime, rain, cloud = "Wet", 8.0, 0.75
            elif minute < 900:
                regime, rain, cloud = "Wet", 18.0, 0.82
            else:
                regime, rain, cloud = "Fair", 0.0, 0.25
            samples.append({
                "minute": minute, "regime": regime, "temperature_c": 27.0,
                "humidity": 0.8, "cloud_cover": cloud, "rain_rate_mm_per_hour": rain,
                "wind_x": 0.2, "wind_z": 0.4,
            })
        report = validate_integrated_day(samples)
        self.assertTrue(report["fair_after_wet"])
        self.assertEqual(report["first_thunderstorm_minute"], 800)

    def test_integrated_day_rejects_fair_regime_with_persistent_rain(self) -> None:
        from scripts.natural_weather_observation import validate_integrated_day

        samples = []
        for minute in range(1_441):
            if minute < 200:
                regime, rain, cloud = "Fair", 0.0, 0.20
            elif minute < 400:
                regime, rain, cloud = "TradeWind", 0.0, 0.35
            elif minute < 600:
                regime, rain, cloud = "Unsettled", 2.0, 0.58
            elif minute < 800:
                regime, rain, cloud = "Wet", 8.0, 0.75
            elif minute < 900:
                regime, rain, cloud = "Wet", 18.0, 0.82
            else:
                # A Fair label alone must not disguise a persistent drizzle.
                regime, rain, cloud = "Fair", 3.5, 0.25
            samples.append({
                "minute": minute, "regime": regime, "temperature_c": 27.0,
                "humidity": 0.8, "cloud_cover": cloud, "rain_rate_mm_per_hour": rain,
                "wind_x": 0.2, "wind_z": 0.4,
            })
        with self.assertRaisesRegex(ValueError, "post-thunderstorm clearing"):
            validate_integrated_day(samples)

    def test_integrated_day_rejects_incomplete_minute_trace(self) -> None:
        from scripts.natural_weather_observation import validate_integrated_day

        with self.assertRaisesRegex(ValueError, "1,441"):
            validate_integrated_day([{"minute": i} for i in range(1_440)])

    def test_integrated_day_recorder_requires_and_records_lightning_events(self) -> None:
        from scripts.natural_weather_observation import record_integrated_day

        samples = []
        for minute in range(1_441):
            if minute < 200:
                regime, rain, cloud = "Fair", 0.0, 0.20
            elif minute < 400:
                regime, rain, cloud = "TradeWind", 0.0, 0.35
            elif minute < 600:
                regime, rain, cloud = "Unsettled", 2.0, 0.58
            elif minute < 800:
                regime, rain, cloud = "Wet", 8.0, 0.75
            elif minute < 900:
                regime, rain, cloud = "Wet", 18.0, 0.82
            else:
                regime, rain, cloud = "Fair", 0.0, 0.25
            samples.append({
                "minute": minute, "regime": regime, "temperature_c": 27.0,
                "humidity": 0.8, "cloud_cover": cloud, "rain_rate_mm_per_hour": rain,
                "wind_x": 0.2, "wind_z": 0.4,
            })
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            log = root / "integrated.log"
            output = root / "integrated.json"
            log.write_text(
                weather_log(samples)
                + "WEATHER_LIGHTNING logical_second=48720 minute=812 strike_count=1 flash_intensity=0.840 thunder_delay_s=3.200\n"
                + "WEATHER_THUNDER logical_second=48724 strike_count=1 thunder_remaining_s=2.400\n",
                encoding="utf-8",
            )
            report = record_integrated_day(log, output)
            self.assertEqual(report["lightning_event_count"], 1)
            self.assertEqual(report["lightning_events"][0]["minute"], 812)
            self.assertEqual(report["thunder_arrival_count"], 1)
            self.assertEqual(report["thunder_arrivals"][0]["logical_second"], 48_724)

    def test_lightning_lifecycle_rejects_early_or_unmatched_thunder(self) -> None:
        from scripts.natural_weather_observation import validate_lightning_lifecycle

        strike = {
            "logical_second": 48_720, "minute": 812, "strike_count": 1,
            "flash_intensity": 0.84, "thunder_delay_s": 3.2,
        }
        too_early = {
            "logical_second": 48_723, "strike_count": 1, "thunder_remaining_s": 2.4,
        }
        with self.assertRaisesRegex(ValueError, "violates distance-derived delay"):
            validate_lightning_lifecycle([strike], [too_early])
        unmatched = {
            "logical_second": 48_724, "strike_count": 2, "thunder_remaining_s": 2.4,
        }
        with self.assertRaisesRegex(ValueError, "no matching lightning"):
            validate_lightning_lifecycle([strike], [unmatched])

    def test_integrated_day_recorder_rejects_missing_lightning(self) -> None:
        from scripts.natural_weather_observation import record_integrated_day

        samples = []
        for minute in range(1_441):
            if minute < 200:
                regime, rain, cloud = "Fair", 0.0, 0.20
            elif minute < 400:
                regime, rain, cloud = "TradeWind", 0.0, 0.35
            elif minute < 600:
                regime, rain, cloud = "Unsettled", 2.0, 0.58
            elif minute < 800:
                regime, rain, cloud = "Wet", 8.0, 0.75
            elif minute < 900:
                regime, rain, cloud = "Wet", 18.0, 0.82
            else:
                regime, rain, cloud = "Fair", 0.0, 0.25
            samples.append({
                "minute": minute, "regime": regime, "temperature_c": 27.0,
                "humidity": 0.8, "cloud_cover": cloud, "rain_rate_mm_per_hour": rain,
                "wind_x": 0.2, "wind_z": 0.4,
            })
        with tempfile.TemporaryDirectory() as temporary:
            log = Path(temporary) / "integrated.log"
            output = Path(temporary) / "integrated.json"
            log.write_text(weather_log(samples), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "no generated lightning"):
                record_integrated_day(log, output)

    def test_integrated_day_rejects_non_finite_state(self) -> None:
        from scripts.natural_weather_observation import validate_integrated_day

        samples = []
        for minute in range(1_441):
            if minute < 200:
                regime, rain, cloud = "Fair", 0.0, 0.20
            elif minute < 400:
                regime, rain, cloud = "TradeWind", 0.0, 0.35
            elif minute < 600:
                regime, rain, cloud = "Unsettled", 2.0, 0.58
            elif minute < 800:
                regime, rain, cloud = "Wet", 8.0, 0.75
            elif minute < 900:
                regime, rain, cloud = "Wet", 18.0, 0.82
            else:
                regime, rain, cloud = "Fair", 0.0, 0.25
            samples.append({
                "minute": minute, "regime": regime, "temperature_c": 27.0,
                "humidity": 0.8, "cloud_cover": cloud, "rain_rate_mm_per_hour": rain,
                "wind_x": 0.2, "wind_z": 0.4,
            })
        samples[500]["cloud_cover"] = float("nan")
        with self.assertRaisesRegex(ValueError, "Non-finite cloud_cover"):
            validate_integrated_day(samples)


if __name__ == "__main__":
    unittest.main()
