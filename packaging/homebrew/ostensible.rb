class Ostensible < Formula
  desc "Mutate code under test and scan mock tautologies to convict tests that cannot fail"
  homepage "https://david-engelmann.github.io/ostensible/"
  version "0.26.1"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.1/ostensible-v0.26.1-aarch64-apple-darwin.tar.gz"
      sha256 "d31c8266952624845b6714dff0a134fce85d8f64d3b1f08a046c7e5e819b4ed0"
    end

    on_intel do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.1/ostensible-v0.26.1-x86_64-apple-darwin.tar.gz"
      sha256 "129eca68ef08490f9fdffdd2062425c70fce0a307df306ae208ba68ad2b668b5"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.1/ostensible-v0.26.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "f8c87cfdb2666fc643903d32a65a369e958ff79fe7b0b2b48cb1cda01612cd42"
    end

    on_intel do
      url "https://github.com/david-engelmann/ostensible/releases/download/v0.26.1/ostensible-v0.26.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "a7b79e3334726758752e003708688103633c6e6b1fec8edd9809d06e2ef1d1bc"
    end
  end

  def install
    bin.install "ostensible"
  end

  test do
    assert_match "ostensible #{version}", shell_output("#{bin}/ostensible --version")
  end
end
