//! Extraction on macOS: Apple Vision at its accurate level, detecting the language itself, with
//! language correction off because it rewrote correct code (ADR 0002).

use objc2::rc::autoreleasepool;
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSString};
use objc2_vision::{VNImageRequestHandler, VNRecognizeTextRequest, VNRequest, VNRequestTextRecognitionLevel};

/// The lines of text Vision finds in an image, in reading order.
pub fn lines(image: &[u8]) -> Result<Vec<String>, String> {
    autoreleasepool(|_| {
        let request = VNRecognizeTextRequest::new();
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        request.setUsesLanguageCorrection(false);
        request.setAutomaticallyDetectsLanguage(true);

        let data = NSData::with_bytes(image);
        let options = NSDictionary::<NSString, AnyObject>::new();
        let handler = VNImageRequestHandler::initWithData_options(VNImageRequestHandler::alloc(), &data, &options);
        let as_request: &VNRequest = &request;
        handler
            .performRequests_error(&NSArray::from_slice(&[as_request]))
            .map_err(|err| err.localizedDescription().to_string())?;

        let Some(observations) = request.results() else {
            return Ok(Vec::new());
        };
        Ok(observations
            .iter()
            .filter_map(|line| line.topCandidates(1).firstObject())
            .map(|best| best.string().to_string())
            .collect())
    })
}
