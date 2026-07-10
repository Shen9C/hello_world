from ai_project_agent import get_banner


def test_banner_contains_keywords() -> None:
    banner = get_banner()
    assert "AGENTS" in banner
    assert "SKILLS" in banner
