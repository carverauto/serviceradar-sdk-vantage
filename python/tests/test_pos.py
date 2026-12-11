# SPDX-License-Identifier: Apache-2.0
import json
from pathlib import Path

import pytest
from serviceradar_vantage import PosEvent

vectors = Path(__file__).resolve().parents[2] / "conformance/vectors/vantage_pos_event_v1.json"
cases = json.loads(vectors.read_text())


@pytest.mark.parametrize("payload", cases["positive"])
def test_pos_round_trip(payload):
    event = PosEvent(json.dumps(payload))
    assert event.to_dict() == payload
    assert json.loads(event.to_json()) == payload


@pytest.mark.parametrize("payload", cases["negative"])
def test_invalid_pos_event(payload):
    with pytest.raises(ValueError):
        PosEvent(json.dumps(payload))
