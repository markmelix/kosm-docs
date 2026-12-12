Output assets/deploy.gif

Require bash
Require bat
Require curl

Set Shell bash
Set FontFamily "JetBrains Mono"
Set FontSize 19
Set Width 760
Set Height 570
Set Padding 21
Set LineHeight 1.15
Set TypingSpeed 75ms
Set Theme { "background": "#180f2d", "foreground": "#f0e5ff", "cursor": "#dca9ff", "green": "#a6e3a1", "blue": "#c5b4ff", "cyan": "#8fdaef" }

Hide
Type@1ms "source demo/session.bash"
Enter
Ctrl+L
Sleep 500ms
Show

Type "ls"
Enter
Sleep 700ms
Type "bat kosm.toml"
Enter
Sleep 1700ms
Type "kosm deploy"
Enter
Sleep 4200ms
Type "curl https://hello.apps.socrat.alchemmist.xyz"
Enter
Sleep 3700ms
Screenshot assets/deploy-poster.png
