FROM busybox:1.37.0

RUN mkdir /www && printf "Hello world" > /www/index.html

USER 65532:65532
EXPOSE 8080
CMD ["httpd", "-f", "-vv", "-p", "8080", "-h", "/www"]
