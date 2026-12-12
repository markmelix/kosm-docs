demo_gap=
demo_prompt_shown=

advance_demo_prompt() {
    if [[ -n $demo_prompt_shown ]]; then
        demo_gap=$'\n'
    fi
    demo_prompt_shown=1
}

PROMPT_COMMAND=advance_demo_prompt
PS1='${demo_gap}$ '
cd demo/example || return

alias bat='bat --color=always --style=plain --paging=never --theme=TwoDark'
alias curl='curl --write-out "\n"'

kosm() {
    printf '%s\n' 'Building hello remotely'
    sleep 3
    printf '%s\n' 'https://hello.apps.socrat.alchemmist.xyz'
}
