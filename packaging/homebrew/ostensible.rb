class Ostensible < Formula
  desc "Mutate code under test and scan mock tautologies to convict tests that cannot fail"
  homepage "https://david-engelmann.github.io/ostensible/"
  version "0.26.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-aarch64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-x86_64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.0/ostensible-v0.26.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "ostensible"
  end

  test do
    assert_match "ostensible #{version}", shell_output("#{bin}/ostensible --version")
  end
end
