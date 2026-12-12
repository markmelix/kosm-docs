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
Set Theme { "background": "#2d174b", "foreground": "#f0dcff", "cursor": "#e4a6ff", "black": "#2d174b", "red": "#ff9de1", "green": "#ecb6ff", "yellow": "#f7baff", "blue": "#bcacff", "magenta": "#e1a1ff", "cyan": "#d2bfff", "white": "#f0dcff", "brightBlack": "#9e76bd", "brightRed": "#ffb9e9", "brightGreen": "#f0caff", "brightYellow": "#ffd0f1", "brightBlue": "#d2c1ff", "brightMagenta": "#f1b6ff", "brightCyan": "#e6ceff", "brightWhite": "#fff3ff" }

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
