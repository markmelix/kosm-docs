unset PROMPT_COMMAND
PS1='$ '
cd demo/example || return

alias bat='bat --color=always --style=plain --paging=never --theme=TwoDark'
alias curl='curl --write-out "\n"'

kosm() {
    printf '%s\n' 'Building hello remotely' 'https://hello.apps.socrat.alchemmist.xyz'
}
