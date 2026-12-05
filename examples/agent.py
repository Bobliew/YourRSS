"""Print up to five citations from the local YourRSS HTTP API using only the standard library."""
import argparse
import json
from urllib.parse import urlencode
from urllib.request import urlopen


def articles(base, keyword, count):
    params = {"q": keyword, "limit": min(count, 100)}
    emitted = 0
    while emitted < count:
        with urlopen(base.rstrip("/") + "/api/v1/articles?" + urlencode(params), timeout=10) as response:
            page = json.load(response)
        for article in page["items"]:
            yield {key: article[key] for key in ("title", "url", "sourceId", "publishedAt")}
            emitted += 1
            if emitted == count:
                return
        if not page["nextCursor"]:
            return
        params["cursor"] = page["nextCursor"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("keyword", nargs="?", default="")
    parser.add_argument("--base", default="http://127.0.0.1:8877")
    parser.add_argument("--count", type=int, default=5)
    args = parser.parse_args()
    for item in articles(args.base, args.keyword, args.count):
        print(json.dumps(item, ensure_ascii=False))
