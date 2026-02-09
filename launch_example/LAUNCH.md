# Launch Instructions

## 1. Start the Auth Delegate

```bash
./srs-auth-delegate --port 8090
```

## 2. Configure SRS

Edit `srs.conf` to specify the host where `srs-auth-delegate` is running.

## 3. Launch SRS in Docker

```bash
docker run --rm -it --name srs \
    -p 1935:1935 -p 1985:1985 -p 8080:8080 \
    -v $(pwd)/srs.conf:/usr/local/srs/conf/srs.conf \
    ossrs/srs:5 \
    ./objs/srs -c /usr/local/srs/conf/srs.conf
```

## 4. Docker Network Access

Since SRS in Docker cannot access `localhost`, either:

- Use your host's IP address in `srs.conf`, or
- Add `--add-host=host.docker.internal:host-gateway` to the docker run command and use `host.docker.internal` in `srs.conf`
