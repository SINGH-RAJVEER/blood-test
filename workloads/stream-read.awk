# Four status and size records per 32-byte block. Prepare once outside timing.
BEGIN {
	block = "200:1024\n503:512\n404:64\n200:256\n"
	for (i = 0; i < 10; i++) block = block block
	for (i = 0; i < 1024; i++) printf "%s", block
}
