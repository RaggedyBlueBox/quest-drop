# Quest Drop share links

This repository hosts the static page behind Quest Drop share links,
published by RaggedyBlueBox (MIT).

A share link carries its quest in the URL fragment
(`https://raggedybluebox.github.io/quest-drop/#<payload>`). Browsers
never send the fragment to the host, so nothing about a quest is
stored on GitHub or any server. The page decodes the payload locally,
shows the quest, and offers a button that opens it in the Quest Drop
app. Anyone with the full link can open it, whenever it was created;
there is no directory or listing of quests anywhere, and the page is
`noindex` with a disallow-all `robots.txt`.

Unofficial and fan-made, not affiliated with, endorsed by, or
sponsored by Rockstar Games or Take-Two Interactive.
