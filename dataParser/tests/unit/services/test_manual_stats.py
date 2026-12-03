import json

from services.manual_stats import carry_over_manual_stats


def test_carries_only_missing_manual_refs(tmp_path):
    prev = tmp_path / "stats.ndjson"
    prev.write_text(
        "\n".join(
            json.dumps({"ref": r})
            for r in ["Grants Skill: Parry", "Legacy of #", "Some normal stat"]
        )
        + "\n",
        encoding="utf-8",
    )
    lines = carry_over_manual_stats(str(prev), new_refs={"Legacy of #"})
    assert [json.loads(line)["ref"] for line in lines] == ["Grants Skill: Parry"]


def test_missing_previous_file_returns_nothing(tmp_path):
    assert carry_over_manual_stats(str(tmp_path / "nope.ndjson"), set()) == []
