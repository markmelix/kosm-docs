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
Set TypingSpeed 105ms
Set Theme { "background": "#180f2d", "foreground": "#f0e5ff", "cursor": "#dca9ff", "green": "#a6e3a1", "blue": "#c5b4ff", "cyan": "#8fdaef" }

Hide
Type@1ms "source demo/session.bash"
Enter
Ctrl+L
Sleep 400ms
Show

Sleep 650ms
Type "l"
Sleep 190ms
Type "s"
Sleep 380ms
Enter
Sleep 1300ms

Type@125ms "bat"
Sleep 260ms
Type " kosm"
Type@100ms ".toml"
Sleep 480ms
Enter
Sleep 2500ms

Type@130ms "kosm"
Sleep 230ms
Type@100ms " deploy"
Sleep 540ms
Enter
Sleep 4600ms

Type@115ms "curl"
Sleep 240ms
Type@90ms " https://"
Type@80ms "hello.apps.socrat"
Sleep 150ms
Type@90ms ".alchemmist.xyz"
Sleep 480ms
Enter
Sleep 4200ms
Screenshot assets/deploy-poster.png
