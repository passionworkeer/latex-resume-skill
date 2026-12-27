"""Stdlib reader for the declarative LaTeX template registry (`registry.json`)."""
import copy
import json
from pathlib import Path

REGISTRY_PATH = Path(__file__).resolve().parents[1] / 'assets/templates/registry.json'


def catalogue():
    data = json.loads(REGISTRY_PATH.read_text(encoding='utf-8'))
    items = []
    for raw in data['templates']:
        item = copy.deepcopy(raw)
        item['thumbnail'] = f"{item['id']}.png"
        item['thumbnails'] = {'zh': f"{item['id']}.png", 'en': f"{item['id']}-en.png"}
        items.append(item)
    return items


def get_template(template_id='classic'):
    for item in catalogue():
        if type(template_id) is str and item['id'] == template_id:
            return item
    raise ValueError('Unknown template; choose ' + ', '.join(item['id'] for item in catalogue()))


def column_split(weights):
    """Choose a section boundary using visible non-whitespace Unicode characters."""
    if len(weights) < 2:
        return None
    total, prefix = sum(weights), 0
    candidates = []
    for index, weight in enumerate(weights[:-1], 1):
        prefix += weight
        candidates.append((abs(prefix - total / 2), index))
    return min(candidates)[1]
