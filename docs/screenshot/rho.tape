# Recorded by make.sh, which fills in @ENV@ and @OUT@.
Output rho.gif
Set Shell "bash"
Set Width 1600
Set Height 760
Set FontSize 17
Set Padding 24
Hide
Type "source @ENV@ && clear" Enter
Show
Type "rho" Enter
Sleep 3s
Type "cargo test fails on parse_duration, can you fix it?"
Sleep 500ms
Enter
Sleep 16s
Screenshot "@OUT@"
Ctrl+C
Sleep 1s
Ctrl+C
